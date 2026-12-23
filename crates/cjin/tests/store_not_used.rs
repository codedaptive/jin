// codechi:test zit
#![cfg(unix)]

use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

fn interpreter() -> String {
    std::env::var_os("PATH")
        .and_then(|path| std::env::split_paths(&path).map(|dir| dir.join("pytest")).find(|file| file.is_file()))
        .and_then(|pytest| fs::read_to_string(pytest).ok())
        .and_then(|script| script.lines().next().and_then(|line| line.strip_prefix("#!")).map(|line| line.trim().to_string()))
        .filter(|program| Path::new(program).is_file())
        .unwrap_or_else(|| "python3".to_string())
}

#[test]
fn a_database_jin_cannot_open_stops_prove_before_launch() {
    let repo = tempfile::tempdir().unwrap();
    let top = repo.path();
    let state = tempfile::tempdir().unwrap();
    fs::create_dir(state.path().join("home")).unwrap();
    fs::create_dir(state.path().join("ting")).unwrap();
    let marker = state.path().join("launched");
    let python = interpreter();
    fs::create_dir(top.join("z")).unwrap();
    fs::write(top.join("jin.toml"), format!(
        "levels = [\"zut\", \"zit\", \"rit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n", serde_json::to_string(&python).unwrap()
    )).unwrap();
    fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
    fs::write(top.join("z/__init__.py"), "").unwrap();
    let test = top.join("z/test_a.py");
    let body = format!("# codechi:test zut\ndef test_a():\n    open({:?}, 'w').write('started')\n", marker.to_str().unwrap());
    fs::write(&test, &body).unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let ting = state.path().join("ccting");
    fs::write(&ting, r##"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  status) echo '{"initialized":true,"version":"1.0.1","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}' ;;
  tests) echo '{"tests":[{"path":"z/test_a.py","level":"zut"}]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":["z/test_a.py"],"testLevels":{"z/test_a.py":"zut"},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"##).unwrap();
    fs::set_permissions(&ting, fs::Permissions::from_mode(0o700)).unwrap();
    let prove = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_cjin"))
            .current_dir(top).env_remove("CJIN_CONFIG")
            .env("CJIN_STATE_DIR", state.path()).env("HOME", state.path().join("home"))
            .env("CCTING_STATE_DIR", state.path().join("ting")).env("CJIN_CCTING", &ting)
            .args(["prove", "--level", "zut"]).args(extra).output().unwrap()
    };
    let initial = prove(&["--full", "--because", "x"]);
    assert_eq!(initial.status.code(), Some(0), "stdout={}\nstderr={}", String::from_utf8_lossy(&initial.stdout), String::from_utf8_lossy(&initial.stderr));
    assert!(marker.exists(), "stdout={}\nstderr={}", String::from_utf8_lossy(&initial.stdout), String::from_utf8_lossy(&initial.stderr));
    fs::remove_file(&marker).unwrap();
    let id = cjin_repo_git::open_repo(top).unwrap().id;
    let store = cjin_store_db::store_path(state.path(), &id);
    assert!(store.exists(), "{}", store.display());
    fs::write(&test, format!("{body}\n")).unwrap();
    let before = b"this is not a SQLite database";
    fs::write(&store, before).unwrap();
    let out = prove(&[]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(4), "stdout={stdout}\nstderr={stderr}");
    assert!(stderr.lines().any(|line| line.starts_with("cjin: store not ready, nothing run: ")), "{stderr}");
    assert_eq!(stderr.lines().last(), Some("tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{stderr}");
    assert!(!marker.exists(), "stdout={stdout}\nstderr={stderr}");
    assert_eq!(fs::read(&store).unwrap(), before);
    assert!(!stdout.contains("full set") && !stderr.contains("full set"), "stdout={stdout}\nstderr={stderr}");
}
