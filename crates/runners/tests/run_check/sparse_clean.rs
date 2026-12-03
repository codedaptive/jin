//! Spec s7: a sparse jj or git folder with nothing changed inside its patterns is clean (`folder_clean`), though its
//! left-out paths are not on disk; one edit to a file inside the patterns makes it not clean. The jj rows skip when jj
//! is not on PATH.

use super::support::TempDir;
use std::fs;
use std::path::Path;
use std::process::Command;

const JJ_CONFIG: [&str; 6] = [
    "--config",
    "user.name=t",
    "--config",
    "user.email=t@example.invalid",
    "--config",
    "snapshot.auto-track=all()",
];

fn jj(dir: &Path, args: &[&str]) {
    let output = Command::new("jj").args(JJ_CONFIG).args(args).current_dir(dir).output().unwrap();
    assert!(output.status.success(), "jj {args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
}

fn jj_runs() -> bool {
    Command::new("jj").arg("--version").output().is_ok_and(|output| output.status.success())
}

fn git(dir: &TempDir, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir.path(""))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", dir.outside("no-global-config"))
        .env("HOME", dir.outside("scratch"))
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
}

fn committed(is_jj: bool) -> TempDir {
    let dir = TempDir::new();
    if is_jj {
        jj(&dir.path(""), &["git", "init", "--colocate"]);
    }
    fs::create_dir(dir.path("keep")).unwrap();
    fs::write(dir.path("keep/k.txt"), "original\n").unwrap();
    fs::create_dir(dir.path("outside")).unwrap();
    fs::write(dir.path("outside/o.txt"), "outside\n").unwrap();
    if is_jj {
        jj(&dir.path(""), &["commit", "-m", "initial"]);
        jj(&dir.path(""), &["sparse", "set", "--clear", "--add", "keep"]);
    } else {
        git(&dir, &["add", "."]);
        git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
        git(&dir, &["sparse-checkout", "set", "--cone", "keep"]);
    }
    dir
}

#[test]
fn a_sparse_folder_is_clean_until_an_edit_inside_its_patterns() {
    let mut failures = Vec::new();
    let has_jj = jj_runs();
    for (name, is_jj, edit, expected) in [
        ("jj clean", true, false, true),
        ("jj edited", true, true, false),
        ("git clean", false, false, true),
        ("git edited", false, true, false),
    ] {
        if is_jj && !has_jj {
            println!("skip: jj is not on PATH");
            continue;
        }
        let dir = committed(is_jj);
        if dir.path("outside/o.txt").exists() || !dir.path("keep/k.txt").is_file() {
            failures.push(format!("{name}: sparse checkout did not leave out outside/o.txt and keep keep/k.txt"));
            continue;
        }
        if edit {
            fs::write(dir.path("keep/k.txt"), "edited\n").unwrap();
        }
        let got = runners::folder_clean(&dir.path(""));
        if got != Ok(expected) {
            failures.push(format!("{name}: expected Ok({expected}), got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
