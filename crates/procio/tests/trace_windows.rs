// codechi:test zit
#![cfg(windows)]

mod common;
#[path = "common/stop_trace.rs"]
mod stop_trace;

use common::TempDir;
use procio::{run_traced, CleanRun, Cmd, Outcome, ReadKind, RunSpec, UnseenWhy};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

fn normalized(path: &Path) -> String {
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = path.to_string_lossy();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    if let Some(unc) = text.strip_prefix(r"UNC\") {
        format!(r"\\{unc}").to_lowercase()
    } else {
        text.to_lowercase()
    }
}

fn spec(mut cmd: Cmd, dir: &TempDir) -> RunSpec {
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.limit = Some(Duration::from_secs(60));
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

#[test]
#[ignore]
fn trace_helper() {
    match std::env::var("JIN_TRACE_HELPER").as_deref() {
        Ok("parent") => {
            fs::read("first.txt").unwrap();
            fs::read("second.txt").unwrap();
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "trace_helper", "--ignored", "--nocapture"])
                .env("JIN_TRACE_HELPER", "child")
                .status()
                .unwrap();
            assert!(status.success(), "child helper failed: {status}");
        }
        Ok("child") => {
            fs::read("third.txt").unwrap();
        }
        Ok("device") => {
            fs::OpenOptions::new().read(true).write(true).open("nul").unwrap().write_all(b"content").unwrap();
            fs::read("real.txt").unwrap();
        }
        Ok("denied") => {
            assert!(fs::read("denied.txt").is_err());
        }
        Ok("kinds") => {
            assert_eq!(fs::read_dir("listed").unwrap().count(), 1);
            assert!(fs::metadata("statted.txt").unwrap().is_file());
            fs::OpenOptions::new().access_mode(0x1).custom_flags(0x0200_0000).open("opened").unwrap();
            assert!(fs::create_dir("existing").is_err());
        }
        other => panic!("unexpected helper mode: {other:?}"),
    }
}

#[test]
fn run_traced_reports_unusable_temp_folder_without_launching() {
    let Some(root) = std::env::var_os("PROCIO_TRACE_BROKEN_TEMP_ROOT") else {
        let dir = TempDir::new();
        let file = dir.path("not-a-directory");
        fs::write(&file, b"").unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env("PROCIO_TRACE_BROKEN_TEMP_ROOT", &dir.0)
            .env("TMP", &file)
            .env("TEMP", &file)
            .output().unwrap();
        assert!(output.status.success(), "{output:?}");
        return;
    };
    let root = Path::new(&root);
    let folder = root.join("not-a-directory");
    let error = fs::create_dir(folder.join("probe")).unwrap_err();
    let mut cmd = common::shell("", "echo started > launched");
    cmd.cwd = Some(root.to_owned());
    let traced = run_traced(
        &RunSpec::new(cmd, root.join("output.log")),
        &CleanRun { keep_env: None, scratch_home: true },
    );
    assert_eq!(traced.report.no_temp_folder, Some(procio::NoTempFolder {
        folder, kind: error.kind(), message: error.to_string(),
    }));
    assert!(matches!(traced.report.outcome, Outcome::CouldNotStart { .. }));
    assert!(traced.report.start_failed.is_some());
    assert!(traced.unseen.is_empty());
    assert!(traced.processes.is_empty());
    assert!(!root.join("launched").try_exists().unwrap());
}

#[test]
fn traces_parent_and_child_reads() {
    let dir = TempDir::new();
    for name in ["first.txt", "second.txt", "third.txt"] {
        fs::write(dir.path(name), "content").unwrap();
    }
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "parent".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    let root = normalized(&dir.0);
    let reads: BTreeSet<_> = traced.read.iter().map(|path| normalized(path)).filter(|path| {
        Path::new(path).starts_with(&root)
    }).collect();
    let expected: BTreeSet<_> = ["first.txt", "second.txt", "third.txt"]
        .into_iter().map(|name| normalized(&dir.path(name))).collect();
    assert_eq!(reads, expected);
    assert!(traced.unseen.is_empty(), "unexpected unseen processes: {:?}", traced.unseen);
}

#[test]
fn device_reads_are_not_recorded() {
    let dir = TempDir::new();
    fs::write(dir.path("real.txt"), "content").unwrap();
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "device".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    let reads: BTreeSet<_> = traced.read.iter().map(|path| normalized(path)).collect();
    assert!(reads.contains(&normalized(&dir.path("real.txt"))), "{reads:?}");
    for path in &traced.read {
        if let Some(name) = path.file_name() {
            assert_ne!(name.to_string_lossy().split('.').next().unwrap_or_default().to_lowercase(), "nul", "{path:?}");
        }
    }
}

#[test]
fn tells_a_listed_folder_and_a_statted_path_from_an_opened_file() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("listed")).unwrap();
    fs::write(dir.path("listed").join("member.txt"), "content").unwrap();
    fs::write(dir.path("statted.txt"), "content").unwrap();
    fs::create_dir(dir.path("opened")).unwrap();
    fs::write(dir.path("opened").join("member.txt"), "content").unwrap();
    fs::create_dir(dir.path("existing")).unwrap();
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "kinds".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    let kinds: BTreeMap<_, _> = traced.kinds.iter().map(|(path, kind)| (normalized(path), *kind)).collect();
    for (name, expected) in [
        ("listed", ReadKind::List),
        ("statted.txt", ReadKind::Probe),
        ("opened", ReadKind::List),
        ("existing", ReadKind::Probe),
    ] {
        assert_eq!(kinds.get(&normalized(&dir.path(name))), Some(&expected), "{name}");
    }
}

#[test]
fn a_refused_read_is_still_a_read() {
    let dir = TempDir::new();
    let path = dir.path("denied.txt");
    fs::write(&path, "content").unwrap();
    let expected = normalized(&path);
    let deny = Command::new("icacls").arg(&path).args(["/deny", "*S-1-1-0:(R)"]).status().unwrap();
    assert!(deny.success(), "icacls deny failed: {deny}");
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "denied".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    let remove = Command::new("icacls").arg(&path).args(["/remove:d", "*S-1-1-0"]).status().unwrap();
    assert!(remove.success(), "icacls remove failed: {remove}");
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    let reads: BTreeSet<_> = traced.read.iter().map(|path| normalized(path)).collect();
    assert!(reads.contains(&expected), "{reads:?}");
}

#[test]
fn names_a_program_that_cannot_be_injected() {
    let dir = TempDir::new();
    let program = Path::new(r"C:\Windows\SysWOW64\cmd.exe");
    assert!(program.is_file(), "C:\\Windows\\SysWOW64\\cmd.exe does not exist");
    let mut cmd = Cmd::new(program.as_os_str());
    cmd.args = ["/d", "/c", "exit 0"].into_iter().map(Into::into).collect();
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    assert!(traced.unseen.iter().any(|item| {
        item.why == UnseenWhy::NotInjected
            && item.program.file_name().is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("cmd.exe"))
    }), "32-bit cmd.exe was not reported as NotInjected: {:?}", traced.unseen);
}
