// codechi:test rit
use super::*;
use cjin_rows::{blob_id, Row, WT};
use cjin_store::{Observations, SavedRun};
use cjin_store_db::open_store;

fn remember_test_file(db: &cjin_store_db::Database, repo: &std::path::Path) {
    use cjin_repo::Repository as _;
    let top = cjin_repo_git::open_repo(repo).unwrap().top;
    let states = cjin_repo_git::Git.file_states(&top).unwrap();
    let roles = cjin_cases::FileRoles([("z/test_a.py".into(), cjin_cases::FileRole::TestFile)].into());
    cjin_procedure::remember_listing_note(
        db, &cjin_repo_git::Git, &top, &states, &cjin_cases::source_key("py", "z"), None, Some(&roles),
    ).unwrap();
}

fn unreadable_results(tests: &[(&str, &str, &[Row])]) -> (Fixture, tempfile::TempDir, String) {
    let (fixture, repo) = python_repo();
    let id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
    let db = open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    for (test, key, rows) in tests {
        db.save_run(&SavedRun {
            test,
            key,
            rows,
            duration_ms: Some(1),
            platform: "p",
            outcome: "error",
            reason: None,
            output: "failed",
            caller: "test",
            group: None,
        }, &[]).unwrap();
    }
    remember_test_file(&db, repo.path());
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    for (test, key, _) in tests {
        assert_eq!(sql.execute("UPDATE observations SET outcome = 'unknown' WHERE test = ?1 AND key = ?2", [test, key]).unwrap(), 1);
    }
    drop(sql);
    (fixture, repo, id)
}

#[test]
fn tests_for_names_each_unread_reason_newest_first() {
    let test = "py:z/test_a.py::test_a";
    let rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes()))];
    let (fixture, repo, id) = unreadable_results(&[(test, "k", &rows)]);
    let newer = fixture.store(&id).save_run(&SavedRun {
        test, key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "error", reason: None, output: "failed", caller: "test", group: None,
    }, &[]).unwrap();
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE test=?1 AND outcome='unknown'", [test]).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE observations SET time=20, outcome=X'ff' WHERE id=?1", [newer]).unwrap(), 1);
    drop(sql);

    let out = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/test_a.py", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().collect::<Vec<_>>(), [
        "the newest result of py:z/test_a.py::test_a is one Jin cannot read or use (unreadable outcome; unknown outcome): its result is missing, and an older result never stands in for it.",
    ]);
}

#[test]
fn tests_for_passes_over_older_damage_and_shows_the_newer_reason() {
    let test = "py:z/test_a.py::test_a";
    let rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes()))];
    let (fixture, repo, id) = unreadable_results(&[(test, "k", &rows)]);
    let newer = fixture.store(&id).save_run(&SavedRun {
        test, key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "fail",
        reason: Some(cjin_rows::Reason::Exit(3)), output: "failed", caller: "test", group: None,
    }, &[]).unwrap();
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE test=?1 AND outcome='unknown'", [test]).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE observations SET time=20 WHERE id=?1", [&newer]).unwrap(), 1);
    drop(sql);

    let json = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/test_a.py", "--json"]).output().unwrap();
    assert_eq!(json.status.code(), Some(0), "{json:?}");
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    let tests = value["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 1, "{value}");
    assert_eq!(tests[0]["test"], test);
    assert_eq!(tests[0]["result_id"], newer);
    assert_eq!(tests[0]["outcome"], "fail");
    assert_eq!(tests[0]["reason"], "exit 3");
    assert!(!String::from_utf8_lossy(&json.stderr).contains("newest result"));

    let text = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/test_a.py"]).output().unwrap();
    assert_eq!(text.status.code(), Some(0), "{text:?}");
    assert!(String::from_utf8_lossy(&text.stdout).lines().any(|line| line == "z/test_a.py fail py:z/test_a.py::test_a (exit 3)"));
    assert!(!String::from_utf8_lossy(&text.stderr).contains("newest result"));
}

#[test]
fn tests_for_missing_history_names_its_records_reasons() {
    let test = "py:z/test_a.py::test_a";
    let rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes()))];
    let (fixture, repo, id) = unreadable_results(&[(test, "k", &rows)]);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE test=?1", [test]).unwrap(), 1);
    let gone = "DELETE FROM input_sets WHERE digest=(SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key='k')";
    assert_eq!(sql.execute(gone, [test]).unwrap(), 1);
    drop(sql);
    let out = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/test_a.py", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("(unknown outcome; unreadable inputs):"), "{stderr}");
}

#[test]
fn tests_for_missing_history_names_a_shared_keyless_record_once() {
    let test = "py:z/test_a.py::test_a";
    let rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes()))];
    let data = [Row::new(WT, "z/data", blob_id(b"input"))];
    let (fixture, repo, id) = unreadable_results(&[(test, "a", &rows), (test, "b", &data)]);
    let lost = fixture.store(&id).save_run(&SavedRun {
        test, key: "lost", rows: &[], duration_ms: Some(1), platform: "p", outcome: "error", reason: None, output: "failed", caller: "test", group: None,
    }, &[]).unwrap();
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE key='a'", []).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE observations SET time=20, outcome=X'ff' WHERE key='b'", []).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE observations SET time=30, key=X'ff' WHERE id=?1", [lost]).unwrap(), 1);
    drop(sql);
    let out = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/data", "z/test_a.py", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().filter(|line| line.contains("the newest result of")).collect::<Vec<_>>(), [
        "the newest result of py:z/test_a.py::test_a is one Jin cannot read or use (unreadable key; unknown outcome): its result is missing, and an older result never stands in for it.",
        "the newest result of py:z/test_a.py::test_a is one Jin cannot read or use (unreadable outcome): its result is missing, and an older result never stands in for it.",
    ], "{stderr}");
}

#[test]
fn tests_for_reports_one_missing_newest_result() {
    let rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes())), Row::new(WT, "z/data", blob_id(b"input"))];
    let (fixture, repo, id) = unreadable_results(&[("py:z/test_a.py::test_a", "k", &rows)]);

    let out = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/test_a.py", "z/data", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(value.get("fault").is_none(), "{value}");
    let tests = value["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 2, "{value}");
    for row in tests {
        assert_eq!(row["test"], "py:z/test_a.py::test_a");
        assert_eq!(row["outcome"], "none");
        assert_eq!(row["result_id"], "");
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<_> = stderr.lines().filter(|line| line.contains("the newest result of")).collect();
    assert_eq!(lines, ["the newest result of py:z/test_a.py::test_a is one Jin cannot read or use (unknown outcome): its result is missing, and an older result never stands in for it."]);
    let observed = open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::ReadOnly).unwrap()
        .observations_of(&["py:z/test_a.py::test_a".into()]).unwrap();
    assert_unknown_outcome(&observed[&("py:z/test_a.py::test_a".into(), "k".into())]);
}

#[test]
fn tests_for_names_a_missing_reason_of_one_test_once() {
    let test = "py:z/test_a.py::test_a";
    let test_rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes()))];
    let data_rows = [Row::new(WT, "z/data", blob_id(b"input"))];
    let (fixture, repo, id) = unreadable_results(&[(test, "k1", &test_rows), (test, "k2", &data_rows)]);
    let observed = open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::ReadOnly).unwrap()
        .observations_of(&[test.into()]).unwrap();
    for key in ["k1", "k2"] {
        assert_unknown_outcome(&observed[&(test.into(), key.into())]);
    }
    let out = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/test_a.py", "z/data", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let tests = value["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 2, "{value}");
    for file in ["z/test_a.py", "z/data"] {
        let row = tests.iter().find(|row| row["file"] == file).unwrap();
        assert_eq!(row["test"], test);
        assert_eq!(row["outcome"], "none");
        assert_eq!(row["result_id"], "");
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<_> = stderr.lines().collect();
    assert_eq!(lines, [
        "the newest result of py:z/test_a.py::test_a is one Jin cannot read or use (unknown outcome): its result is missing, and an older result never stands in for it.",
    ]);
}

#[test]
fn tests_for_reports_each_missing_newest_result() {
    let rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes())), Row::new(WT, "z/data", blob_id(b"input"))];
    let (fixture, repo, _) = unreadable_results(&[
        ("py:z/test_a.py::test_a", "k", &rows), ("py:z/test_a.py::test_b", "k", &rows),
    ]);
    let out = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/test_a.py", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(value.get("fault").is_none(), "{value}");
    let tests = value["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 2, "{value}");
    for test in ["py:z/test_a.py::test_a", "py:z/test_a.py::test_b"] {
        let rows: Vec<_> = tests.iter().filter(|row| row["test"] == test).collect();
        assert_eq!(rows.len(), 1, "{value}");
        assert_eq!(rows[0]["outcome"], "none");
        assert_eq!(rows[0]["result_id"], "");
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut lines: Vec<_> = stderr.lines().filter(|line| line.contains("the newest result of")).collect();
    lines.sort_unstable();
    assert_eq!(lines, [
        "the newest result of py:z/test_a.py::test_a is one Jin cannot read or use (unknown outcome): its result is missing, and an older result never stands in for it.",
        "the newest result of py:z/test_a.py::test_b is one Jin cannot read or use (unknown outcome): its result is missing, and an older result never stands in for it.",
    ]);
}

#[test]
fn tests_for_selects_one_result_across_keys_on_the_same_content() {
    let rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes()))];
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for ((k1, time1), (k2, time2), winner) in [
        (("pass", 10), ("error", 20), "error"),
        (("skipped", 20), ("fail", 10), "fail"),
    ] {
        let (fixture, repo) = python_repo();
        let id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
        let db = open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
        let [id1, id2] = [("k1", k1), ("k2", k2)].map(|(key, outcome)| db.save_run(&SavedRun {
            test: "py:z/test_a.py::test_a", key, rows: &rows, duration_ms: Some(1), platform: "p", outcome, reason: None, output: "ran", caller: "test", group: None,
        }, &[]).unwrap());
        remember_test_file(&db, repo.path());
        drop(db);
        let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
        for (time, result) in [(time1, &id1), (time2, &id2)] {
            assert_eq!(sql.execute("UPDATE observations SET time=?1 WHERE id=?2", rusqlite::params![time, result]).unwrap(), 1);
        }
        drop(sql);
        let out = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
            .args(["tests-for", "z/test_a.py", "--json"]).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let tests = value["tests"].as_array().unwrap();
        assert_eq!(tests.len(), 1, "{k1}, {k2}: {value}");
        actual.push(serde_json::json!([tests[0]["outcome"], tests[0]["result_id"]]));
        expected.push(serde_json::json!([winner, id2]));
    }
    assert_eq!(actual, expected);
}

fn older_then_newer(outcomes: [&str; 2], change_newer: Option<&str>) -> ([String; 2], serde_json::Value, Vec<String>) {
    let (fixture, repo) = python_repo();
    let id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
    let rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes()))];
    let db = open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let [older, newer] = outcomes.map(|outcome| db.save_run(&SavedRun {
        test: "py:z/test_a.py::test_a", key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome, reason: None, output: "ran", caller: "test", group: None,
    }, &[]).unwrap());
    remember_test_file(&db, repo.path());
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    for (time, result) in [(10, &older), (20, &newer)] {
        assert_eq!(sql.execute("UPDATE observations SET time=?1 WHERE id=?2", rusqlite::params![time, result]).unwrap(), 1);
    }
    if let Some(change) = change_newer {
        assert_eq!(sql.execute(change, [&newer]).unwrap(), 1);
    }
    drop(sql);
    let out = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/test_a.py", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["tests"].as_array().unwrap().len(), 1, "{value}");
    let lines = String::from_utf8_lossy(&out.stderr).lines()
        .filter(|line| line.contains("the newest result of")).map(str::to_string).collect();
    ([older, newer], value["tests"][0].clone(), lines)
}

#[test]
fn tests_for_gives_a_newer_skip_unless_an_older_failure_outranks_it() {
    for (case, newer_outcome, change, older_outcome, shown, outcome) in [
        ("a newer skip over a pass", "skipped", None, "pass", 1, "skipped"),
        ("a failure under a newer skip", "skipped", None, "fail", 0, "fail"),
        ("a fail and a newer pass of one code", "pass", None, "fail", 0, "disputed"),
        ("a newer error its output shows skipped", "error", Some("UPDATE outputs SET text='the runner did not run exactly one test: 1 skipped' WHERE id=?1"), "pass", 1, "skipped"),
    ] {
        let (ids, row, lines) = older_then_newer([older_outcome, newer_outcome], change);
        assert_eq!(row["result_id"], ids[shown], "{case}: {row}");
        assert_eq!(row["outcome"], outcome, "{case}: {row}");
        assert!(lines.is_empty(), "{case}: {lines:?}");
    }
}

#[test]
fn tests_for_json_gives_each_stored_results_reason_or_null() {
    let cases = [
        ("py:z/test_a.py::exited", "fail", Some(cjin_rows::Reason::Exit(3)), None, "fail", serde_json::json!("exit 3")),
        ("py:z/test_a.py::unrecorded", "fail", None, None, "fail", serde_json::Value::Null),
        ("py:z/test_a.py::skips", "skipped", Some(cjin_rows::Reason::Exit(3)), None, "skipped", serde_json::Value::Null),
        ("py:z/test_a.py::earlier_skip", "error", Some(cjin_rows::Reason::Exit(3)),
            Some("the runner did not run exactly one test: 1 skipped"), "skipped", serde_json::Value::Null),
    ];
    let (fixture, repo) = python_repo();
    let id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
    let rows = [Row::new(WT, "z/test_a.py", blob_id(PY_TEST.as_bytes()))];
    let db = open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let mut rewrites = Vec::new();
    for (test, outcome, reason, rewrite, ..) in &cases {
        let result = db.save_run(&SavedRun {
            test, key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome, reason: reason.clone(), output: "ran", caller: "test", group: None,
        }, &[]).unwrap();
        if let Some(text) = rewrite {
            rewrites.push((result, *text));
        }
    }
    remember_test_file(&db, repo.path());
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    for (result, text) in rewrites {
        assert_eq!(sql.execute("UPDATE outputs SET text=?2 WHERE id=?1", rusqlite::params![result, text]).unwrap(), 1);
    }
    drop(sql);
    let out = fake_command(&fixture).current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["tests-for", "z/test_a.py", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let tests = value["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 4, "{value}");
    for (test, .., outcome, reason) in &cases {
        let row = tests.iter().find(|row| row["test"] == *test).unwrap();
        assert_eq!(row["outcome"], *outcome, "{row}");
        assert_eq!(row.get("reason"), Some(reason), "{row}");
    }
}

#[test]
fn tests_for_shows_the_older_result_when_the_newest_is_cleared() {
    let ([older, _], row, lines) = older_then_newer(["pass", "error"], Some("UPDATE observations SET forgotten=1 WHERE id=?1"));
    assert_eq!(row["result_id"], older, "{row}");
    assert_eq!(row["outcome"], "pass", "{row}");
    assert!(lines.is_empty(), "{lines:?}");
}

#[test]
fn tests_for_shows_none_when_the_newest_output_is_damaged() {
    let (_, row, lines) = older_then_newer(["pass", "error"], Some("UPDATE outputs SET text=X'00ff' WHERE id=?1"));
    assert_eq!(row["result_id"], "", "{row}");
    assert_eq!(row["outcome"], "none", "{row}");
    assert_eq!(lines, [
        "the newest result of py:z/test_a.py::test_a is one Jin cannot read or use (its output cannot be decoded): its result is missing, and an older result never stands in for it.",
    ]);
}
