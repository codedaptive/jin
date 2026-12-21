// codechi:test zit
#![cfg(unix)]

#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use ccsrv_db::OpenMode;
use scratch_ting::ScratchTing;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn a_database_jin_cannot_open_stops_prove_before_launch() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    fs::create_dir(top.join("z")).unwrap();
    fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n").unwrap();
    fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
    fs::write(top.join("z/__init__.py"), "").unwrap();
    fs::write(top.join("z/test_fail.py"), "# codechi:test zut\n\ndef test_fail():\n    assert False\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    fs::write(top.join("z/notes.txt"), "changed\n").unwrap();
    assert!(Command::new("git").current_dir(top).args(["add", "z/notes.txt"]).status().unwrap().success());

    let state = ting.wrapper().parent().unwrap().parent().unwrap().join("jin");
    let repo = cjin_repo_git::open_repo(top).unwrap();
    let path = cjin_store_db::store_path(&state, &repo.id);
    drop(cjin_store_db::open_store(&state, &repo.id, OpenMode::Write).unwrap());
    let version: i32;
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        version = conn.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id = 'ccjin'", [], |row| row.get(0)).unwrap();
        assert_eq!(conn.execute("UPDATE _storagekit_migrations SET version = version + 1 WHERE kit_id = 'ccjin'", []).unwrap(), 1);
    }
    let before = fs::read(&path).unwrap();
    let fake = ting.wrapper().with_file_name("ccting-fake");
    fs::write(&fake, r##"#!/bin/sh
case "$1" in
  status) echo '{"initialized":true,"version":"1.1.4","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}' ;;
  checkpoint) echo '{"fresh":true,"pending":0}' ;;
  --version) echo "1.1.4 (fixture)" ;;
  tests) echo '{"tests":[]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"##).unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o700)).unwrap();
    let out = ting.cjin().current_dir(top).env("CJIN_CCTING", &fake)
        .env("CCTING_STATE_DIR", ting.wrapper().parent().unwrap().parent().unwrap().join("ting"))
        .args(["prove", "--level", "zut"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let open = format!("the database {} has schema {}, newer than this program's {}; install the newer program", path.display(), version + 1, version);
    assert_eq!(out.status.code(), Some(4), "stdout: {stdout}\nstderr: {stderr}");
    assert!(stderr.contains(&format!("store not ready, nothing run: {open}")), "{stderr}");
    assert_eq!(stderr.lines().last(), Some("tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, ccjin prune first"), "{stderr}");
    assert_eq!(stderr.matches("cannot use its store").count(), 1, "{stderr}");
    assert!(!stdout.contains("cannot use its store"), "{stdout}");
    assert!(!stdout.contains("test_fail") && !stderr.contains("test_fail"), "{stdout} {stderr}");
    assert!(!stdout.contains("full set") && !stderr.contains("full set"), "{stdout} {stderr}");
    assert_eq!(fs::read(&path).unwrap(), before);
}
