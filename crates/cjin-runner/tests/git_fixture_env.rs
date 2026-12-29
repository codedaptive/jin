// codechi:test zit
#![cfg(unix)]

mod fixture;

use std::{collections::BTreeMap, env, fs, path::{Path, PathBuf}, process::Command};

fn isolate_config(command: &mut Command, home: &Path) {
    command
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1");
}

fn commit_file(top: &Path, name: &str) {
    fs::create_dir(top).unwrap();
    fs::write(top.join(name), name).unwrap();
    let email = format!("{name}@example.invalid");
    for args in [
        vec!["init"],
        vec!["config", "user.name", name],
        vec!["config", "user.email", &email],
        vec!["add", "--", name],
        vec!["commit", "--no-gpg-sign", "-m", name],
    ] {
        let mut command = fixture::git(top);
        isolate_config(&mut command, top);
        let output = command.args(args).output().unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

fn snapshot(folder: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut entries = BTreeMap::new();
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            entries.extend(snapshot(&path));
            entries.insert(path, None);
        } else {
            let bytes = fs::read(&path).unwrap();
            entries.insert(path, Some(bytes));
        }
    }
    entries
}

#[test]
fn fixture_git_stays_in_its_repository() {
    let dir = tempfile::tempdir().unwrap();
    let outer = dir.path().join("outer");
    commit_file(&outer, "outer");
    let git_dir = outer.join(".git");
    let before = snapshot(&git_dir);

    let mut child = Command::new(env::current_exe().unwrap());
    procio::clear_git_overrides(&mut child);
    isolate_config(&mut child, dir.path());
    let output = child
        .env("CJIN_FIXTURE_GIT_ENV_CHILD", "1")
        .env("GIT_DIR", &git_dir)
        .env("GIT_WORK_TREE", &outer)
        .env("GIT_INDEX_FILE", git_dir.join("index"))
        .env("GIT_CEILING_DIRECTORIES", &outer)
        .args(["--exact", "inner", "--nocapture"])
        .output()
        .unwrap();

    assert!(snapshot(&git_dir) == before, "outer .git changed: {output:?}");
    assert!(output.status.success(), "child failed: {output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "child did not run inner: {output:?}");
}

#[test]
fn inner() {
    if env::var_os("CJIN_FIXTURE_GIT_ENV_CHILD").as_deref() != Some(std::ffi::OsStr::new("1")) {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let inner = dir.path().join("inner");
    commit_file(&inner, "inner");
    assert!(inner.join(".git").is_dir());
    let output = fixture::git(&inner).args(["log", "-1", "--format=%s"]).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"inner\n");
}
