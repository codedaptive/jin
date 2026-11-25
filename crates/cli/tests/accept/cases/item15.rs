//! Item 15: `tensile install` and `uninstall` into a temporary home place and remove exactly their own files.
//! The verb is reached as the `tensile` program beside the built tn when the build has one, else as `tn install`;
//! every check names which. HOME is the world's empty home holding one bystander file, and stdin is null, so the
//! skill offer must not wait for an answer. The bin folder install picks is read from what it placed.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::support::{
    cmd_env, new_repo, receipt_files, run_case, snapshot, snapshot_diff, tn, wait_ran, write_file, Checks, Ran, World,
};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

const LIB: &str = "#[test]\nfn t_one() {\n    assert_eq!(1 + 1, 2);\n}\n";

/// The longest one install, uninstall or --version call may take: they copy a file and write a few more.
const LIMIT: Duration = Duration::from_secs(60);

#[test]
#[ignore = "acceptance: make accept"]
fn item_15_install_and_uninstall_place_and_remove_exactly_their_files() {
    run_case(15, |w, c| {
        write_file(&w.home, ".local/bin/other-tool", "#!/bin/sh\necho other\n");
        let repo = new_repo(w, "fifteen", &[("tensile.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let ran = tn(w, &repo, &["run"]);
        let made = ran.code == Some(0) && !receipt_files(&repo, "demo").is_empty();
        c.check(made, &format!("tn run exits 0 and leaves a receipt, saw {}", ran.shown()));
        let receipts_dir = repo.join("validation/tensile");
        let receipts = snapshot(&receipts_dir);
        let home = snapshot(&w.home);
        let outside = outside_home(w);
        let (program, how) = installer();

        if !verb(c, w, &repo, (&program, &how), "install") {
            return;
        }
        let installed = snapshot(&w.home);
        let added: Vec<&String> = installed.keys().filter(|rel| !home.contains_key(*rel)).collect();
        c.check(!added.is_empty(), &format!("{how} install places at least one file in the home, saw none"));
        let kept = home.iter().all(|(rel, bytes)| installed.get(rel) == Some(bytes));
        c.check(kept, &format!("{how} install leaves the home's own files (other-tool) as they were"));
        let runs = added.iter().any(|rel| version_runs(w, &w.home.join(rel)));
        c.check(runs, &format!("a program {how} install placed runs (--version exits 0), saw none of {added:?}"));
        let diff = snapshot_diff(&outside, &outside_home(w));
        c.check(diff.is_none(), &format!("{how} install places nothing outside the home, saw {diff:?}"));

        if !verb(c, w, &repo, (&program, &how), "install") {
            return;
        }
        let diff = snapshot_diff(&installed, &snapshot(&w.home));
        c.check(diff.is_none(), &format!("{how} install twice gives the same files, saw {diff:?}"));

        if !verb(c, w, &repo, (&program, &how), "uninstall") {
            return;
        }
        let diff = snapshot_diff(&home, &snapshot(&w.home));
        c.check(diff.is_none(), &format!("after uninstall the home is as before install ({how}), saw {diff:?}"));
        let diff = snapshot_diff(&receipts, &snapshot(&receipts_dir));
        c.check(diff.is_none(), &format!("uninstall ({how}) leaves the receipts untouched, saw {diff:?}"));
    });
}

/// The `tensile` program beside the built tn when there is one, else tn itself; and how the verb reads ("tensile" or
/// "tn"), for the checks' messages.
fn installer() -> (PathBuf, String) {
    let tn = PathBuf::from(env!("CARGO_BIN_EXE_tn"));
    let tensile = tn.with_file_name("tensile");
    if tensile.is_file() {
        (tensile, "tensile".to_string())
    } else {
        (tn, "tn".to_string())
    }
}

/// Runs `<program> <name>` in `dir` and checks it exits 0; false, with the failure recorded, when it does not. A verb
/// this build refuses (exit 2, "not in this build") is recorded as that, first.
fn verb(c: &mut Checks, w: &World, dir: &Path, (program, how): (&Path, &str), name: &str) -> bool {
    let ran = run(w, dir, program, &[name]);
    let text = format!("{}{}", ran.stdout, ran.stderr);
    let refused = if ran.code == Some(2) && text.contains("not in this build") { "refused: not in this build; " } else { "" };
    let ok = ran.code == Some(0);
    c.check(ok, &format!("{how} {name}: {refused}want exit 0, saw {}", ran.shown()));
    ok
}

/// True when `file` is an executable file (on unix, one with an exec bit) and `file --version` exits 0.
fn version_runs(w: &World, file: &Path) -> bool {
    let executable = file.is_file();
    #[cfg(unix)]
    let executable = executable && {
        use std::os::unix::fs::PermissionsExt;
        file.metadata().is_ok_and(|meta| meta.permissions().mode() & 0o111 != 0)
    };
    executable && run(w, &w.root, file, &["--version"]).code == Some(0)
}

/// Runs `program` with `args` in `dir`, with the world's environment and no stdin.
fn run(w: &World, dir: &Path, program: &Path, args: &[&str]) -> Ran {
    let mut cmd = Command::new(program);
    cmd.args(args).current_dir(dir);
    cmd_env(w, &mut cmd);
    let child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    wait_ran(child.unwrap_or_else(|e| panic!("start {}: {e}", program.display())), LIMIT)
}

/// Every file in the world outside its home, less the repositories' .git folders, which git rewrites on its own.
fn outside_home(w: &World) -> BTreeMap<String, Vec<u8>> {
    let mut files = snapshot(&w.root);
    files.retain(|rel, _| !rel.starts_with("home/") && !rel.contains("/.git/"));
    files
}
