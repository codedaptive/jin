// codechi:test zit
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::current_sid::current_sid;
use super::deny::deny;
use super::put_back::put_back;
use crate::kind::Kind;

fn line(label: &str, text: &str) {
    if text.trim().is_empty() {
        println!("diag {label}: (empty)");
    }
    for l in text.lines().filter(|l| !l.trim().is_empty()) {
        println!("diag {label}: {}", l.trim_end());
    }
}

fn run<I, S>(label: &str, program: &str, args: I)
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    match Command::new(program).args(args).output() {
        Ok(out) => {
            line(label, &format!("exit {:?}", out.status.code()));
            line(label, &String::from_utf8_lossy(&out.stdout));
            let stderr = String::from_utf8_lossy(&out.stderr);
            if !stderr.trim().is_empty() {
                line(&format!("{label} stderr"), &stderr);
            }
        }
        Err(e) => line(label, &format!("could not start {program}: {e}")),
    }
}

fn probe(label: &str, result: io::Result<()>) {
    match result {
        Ok(()) => line(label, "Ok"),
        Err(e) => line(label, &format!("Err kind={:?} os={:?} {e}", e.kind(), e.raw_os_error())),
    }
}

fn name(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

fn acls(stage: &str, paths: &[&Path]) {
    for path in paths {
        run(&format!("{stage} acl {}", name(path)), "icacls", [path.as_os_str()]);
    }
}

fn owner(stage: &str, path: &Path) {
    let quoted = path.display().to_string().replace('\'', "''");
    let script = format!("(Get-Acl -LiteralPath '{quoted}').Owner");
    run(&format!("{stage} owner {}", name(path)), "powershell", ["-NoProfile", "-NonInteractive", "-Command", script.as_str()]);
}

fn probes(stage: &str, inner: &Path) {
    probe(&format!("{stage} read_dir inner"), fs::read_dir(inner).map(drop));
    probe(&format!("{stage} open child"), fs::File::open(inner.join("child")).map(drop));
    probe(&format!("{stage} read_dir sub"), fs::read_dir(inner.join("sub")).map(drop));
}

struct Scratch {
    root: PathBuf,
    sid: String,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let inner = self.root.join("inner");
        let entry = format!("*{}", self.sid);
        run("cleanup remove deny inner", "icacls", [inner.as_os_str(), OsStr::new("/remove:d"), OsStr::new(&entry)]);
        run("cleanup reset", "icacls", [self.root.as_os_str(), OsStr::new("/reset"), OsStr::new("/T"), OsStr::new("/C"), OsStr::new("/Q")]);
        if let Err(e) = fs::remove_dir_all(&self.root) {
            line("cleanup remove scratch", &e.to_string());
        }
    }
}

fn by_hand(stage: &str, scratch: &Scratch, tree: bool, kept: &[&Path]) {
    let inner = scratch.root.join("inner");
    let acl = std::env::temp_dir().join(format!("deny-access-diag-{}-{stage}.acl", std::process::id()));
    let tree_arg: Option<&str> = tree.then_some("/T");
    let entry = format!("*{}:(OI)(CI)(R)", scratch.sid);
    run(&format!("{stage} save"), "icacls", [inner.as_os_str(), OsStr::new("/save"), acl.as_os_str(), OsStr::new("/T")]);
    let between = inner.join(format!("made-between-{stage}"));
    probe(&format!("{stage} write made-between"), fs::write(&between, b"new"));
    let mut deny_args = vec![inner.as_os_str(), OsStr::new("/deny"), OsStr::new(&entry)];
    deny_args.extend(tree_arg.map(OsStr::new));
    run(&format!("{stage} deny"), "icacls", deny_args);
    probes(stage, &inner);
    let during = inner.join(format!("made-during-{stage}"));
    probe(&format!("{stage} write made-during"), fs::write(&during, b"new"));
    probe(&format!("{stage} open made-between"), fs::File::open(&between).map(drop));
    probe(&format!("{stage} open made-during"), fs::File::open(&during).map(drop));
    let mut paths = kept.to_vec();
    paths.extend([between.as_path(), during.as_path()]);
    acls(&format!("{stage} denied"), &paths);
    run(&format!("{stage} restore"), "icacls", [scratch.root.as_os_str(), OsStr::new("/restore"), acl.as_os_str()]);
    let _ = fs::remove_file(&acl);
    acls(&format!("{stage} restored"), &paths);
    probes(&format!("{stage} restored"), &inner);
    probe(&format!("{stage} restored open made-between"), fs::File::open(&between).map(drop));
    probe(&format!("{stage} restored open made-during"), fs::File::open(&during).map(drop));
}

#[test]
fn folder_deny_diagnostic() {
    let sid = match current_sid() {
        Ok(sid) => sid,
        Err(e) => return line("sid", &e),
    };
    line("sid", &sid);
    let root = std::env::temp_dir().join(format!("deny-access-diag-{}", std::process::id()));
    let scratch = Scratch { root: root.clone(), sid: sid.clone() };
    let inner = root.join("inner");
    let child = inner.join("child");
    let sub = inner.join("sub");
    let own = inner.join("own-deny");
    probe("setup sub", fs::create_dir_all(&sub));
    probe("setup child", fs::write(&child, b"secret"));
    probe("setup own-deny", fs::write(&own, b"secret"));
    run("setup own-deny deny", "icacls", [own.as_os_str(), OsStr::new("/deny"), OsStr::new("*S-1-5-7:(W)")]);
    run("whoami user", "whoami", ["/user"]);
    run("whoami groups", "whoami", ["/groups"]);
    run("whoami priv", "whoami", ["/priv"]);
    for path in [&root, &inner, &child, &sub, &own] {
        owner("before", path);
    }
    let kept = [inner.as_path(), child.as_path(), sub.as_path(), own.as_path()];
    acls("before", &kept);
    probes("before", &inner);

    let saved = deny(&inner, Kind::Folder);
    match &saved {
        Ok(s) => line("code deny", &format!("Ok saved {}", s.acl.display())),
        Err(e) => line("code deny", &format!("Err {e}")),
    }
    probes("code", &inner);
    let during = inner.join("made-during-code");
    probe("code write made-during", fs::write(&during, b"new"));
    probe("code open made-during", fs::File::open(&during).map(drop));
    let mut paths = kept.to_vec();
    paths.push(during.as_path());
    acls("code denied", &paths);
    if let Ok(saved) = &saved {
        match put_back(&inner, saved) {
            Ok(()) => line("code restore", "Ok"),
            Err(e) => line("code restore", &format!("Err {e}")),
        }
    }
    acls("code restored", &paths);
    probes("code restored", &inner);
    probe("code restored open made-during", fs::File::open(&during).map(drop));

    let lone = format!("*{sid}:(R)");
    run("lone deny child", "icacls", [child.as_os_str(), OsStr::new("/deny"), OsStr::new(&lone)]);
    probe("lone open child", fs::File::open(&child).map(drop));
    acls("lone denied", &[child.as_path()]);
    let remove = format!("*{sid}");
    run("lone remove child", "icacls", [child.as_os_str(), OsStr::new("/remove:d"), OsStr::new(&remove)]);
    acls("lone removed", &[child.as_path()]);

    by_hand("tree", &scratch, true, &kept);
    by_hand("inherit", &scratch, false, &kept);
    drop(scratch);
}
