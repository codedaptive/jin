// codechi:test zit

#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "json/throwaway_repo.rs"]
mod throwaway_repo;

#[test]
fn show_by_id_answers_each_kind_of_record() {
    use cjin_store::{Observations, SavedRun};

    let ting = scratch_ting::ScratchTing::new();
    ting.write_wrapper("#!/bin/sh\nexit 2\n", "@echo off\r\nexit /b 2\r\n");
    let repo = throwaway_repo::throwaway_repo(&[("jin.toml", "levels=['zut','zit','rit']\n")]);
    let state = tempfile::tempdir().unwrap();
    let id = cjin_repo_git::open_repo(repo.path()).unwrap().id;
    let name = cjin_store_db::repo_folder_name(&id, cfg!(windows));
    let path = cjin_store_db::store_path(state.path(), name);
    let db = cjin_store_db::open_store(state.path(), name, &id, ccsrv_db::OpenMode::Write).unwrap();
    let save = |test, outcome, output| db.save_run(&SavedRun {
        test, key: "k", rows: &[], duration_ms: 1, platform: "p", outcome, reason: None, output, caller: "test", group: None,
    }).unwrap();
    let fail = save("p:fail", "fail", "boom\n");
    let skip = save("p:skip", "skipped", "");
    let damaged = save("p:broken", "error", "x");
    drop(db);
    let sql = |query, args: &[&str]| {
        let conn = rusqlite::Connection::open(&path).unwrap();
        assert_eq!(conn.execute(query, rusqlite::params_from_iter(args)).unwrap(), 1);
    };
    sql("DELETE FROM outputs WHERE id = ?1", &[&damaged]);
    let show = |args: &[&str], exit| {
        let out = cjin_under_test::cjin_under_test(&ting.cjin())
            .current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
            .env("CJIN_STATE_DIR", state.path()).arg("show").args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(exit), "{args:?}: {out:?}");
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    assert_eq!(show(&[&fail], 0).0, "boom\n");
    assert!(show(&[&skip], 0).0.contains("the test did not run"));
    let (stdout, stderr) = show(&[&damaged], 0);
    assert!(stdout.contains("is missing") && stdout.contains("p:broken"), "{stdout}");
    assert!(!stderr.contains("tool fault"), "{stderr}");
    let (_, unknown) = show(&["nope"], 4);
    assert!(unknown.contains("nope"));
    assert_eq!(unknown.lines().last(), Some("cjin: tool fault: usage; slower path: cjin show --help"));
    show(&[], 0);
    sql("UPDATE _storagekit_migrations SET version = version + 1 WHERE kit_id = 'ccjin'", &[]);
    assert!(show(&["r1"], 4).1.lines().last().unwrap().starts_with("cjin: tool fault: store-not-ready;"));
}

#[test]
fn show_rejects_a_second_word() {
    let ting = scratch_ting::ScratchTing::new();
    ting.write_wrapper("#!/bin/sh\nexit 0\n", "@echo off\r\nexit /b 0\r\n");
    let repo = tempfile::tempdir().unwrap();
    for (args, cause) in [
        (&["show", "r1", "r2"][..], "show does not take r2."),
        (&["show", "-x", "r1"][..], "show does not take -x."),
    ] {
        let output = cjin_under_test::cjin_under_test(&ting.cjin())
            .current_dir(repo.path())
            .args(args)
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(4), "{args:?}: {stderr}");
        assert!(stderr.contains(cause), "{args:?}: {stderr}");
        assert_eq!(stderr.lines().last(), Some("cjin: tool fault: usage; slower path: cjin show --help"), "{args:?}: {stderr}");
    }
}
