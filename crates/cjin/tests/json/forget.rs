// codechi:test rit
use super::*;
use cjin_store::{History, Observations, Observed, SavedRun};

fn stored(observed: &Observed) -> usize {
    match observed {
        Observed::Read(rows) => rows.len(),
        Observed::Missing(reason) => panic!("unexpected missing record: {reason}"),
    }
}

fn seed(fixture: &Fixture, test: &str, outcomes: &[(&str, &str)], output: &str) {
    let db = fixture.store();
    for (key, outcome) in outcomes {
        let run = SavedRun {
            test, key, rows: &[], duration_ms: 1, platform: "p", outcome, output, caller: "test", group: None,
        };
        db.save_run(&run).unwrap();
    }
}

fn forget(fixture: &Fixture, test: &str) -> std::process::Output {
    fixture.command().args(["forget", test, "--because", "flaky machine"]).output().unwrap()
}

#[test]
fn forget_judges_every_matching_registration_together_and_clears_only_an_error_or_a_dispute() {
    let (fixture, repo, id) = doc_test_repo();
    for (test, outcomes, cleared) in [
        ("p:error", &[("k", "error")][..], true),
        ("p:disputed", &[("k", "pass"), ("k", "fail")], true),
        ("p:split", &[("k", "pass"), ("other", "fail")], true),
        ("p:fail", &[("k", "fail"), ("other", "fail")], false),
        ("p:pass", &[("k", "pass")], false),
    ] {
        let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
        for (key, outcome) in outcomes {
            db.save_run(&SavedRun {
                test, key, rows: &[], duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
            }).unwrap();
        }
        drop(db);
        let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "flaky machine"]).output().unwrap();
        assert_eq!(out.status.code(), Some(if cleared { 0 } else { 4 }), "{test}: {out:?}");
        let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
        let left = db.observations_of(&[test.to_string()]).unwrap();
        assert_eq!(left.is_empty(), cleared, "{test}");
        if !cleared {
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(stderr.contains("forget clears only an error or a dispute"), "{out:?}");
            assert_eq!(
                stderr.lines().rfind(|line| !line.is_empty()),
                Some("tool fault: not-forgettable; slower path: prove after the change"),
                "{test}"
            );
        }
    }
}

#[test]
fn forget_names_a_record_it_cannot_read_once() {
    let bogus = "UPDATE observations SET outcome = 'bogus' WHERE test = ?1 AND key = ?2";
    let nothing = "has no result on this tree; nothing to forget.";
    let unreadable = "UPDATE observations SET key = X'00ff' WHERE test = ?1 AND key = ?2";
    for (name, test, keys, seeds, before_len, missing, why, message, findings) in [
        ("missing only", "p:bad", &["k"][..], &[(bogus, "k")][..],
            1, &[("k", "unknown outcome")][..], "unknown outcome", nothing, 0),
        ("beside a readable error", "p:mixed", &["good", "bad"], &[(bogus, "bad")],
            2, &[("bad", "unknown outcome")], "unknown outcome", "forgot 1 observations", 1),
        ("only an unreadable key", "p:keyless", &["k"], &[(unreadable, "k")],
            1, &[("", "unreadable key")], "unreadable key", nothing, 0),
        ("two unreadable records", "p:twice", &["a", "b", "c"], &[(bogus, "a"), (unreadable, "c")],
            2, &[("a", "unknown outcome"), ("b", "unreadable key")], "unknown outcome", nothing, 0),
    ] {
        let (fixture, repo, id) = doc_test_repo();
        let open = || cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
        let db = open();
        for key in keys {
            db.save_run(&SavedRun {
                test, key, rows: &[], duration_ms: 1, platform: "p", outcome: "error", output: "", caller: "test", group: None,
            }).unwrap();
        }
        drop(db);
        let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, &id)).unwrap();
        for &(seed, key) in seeds {
            assert_eq!(sql.execute(seed, [test, key]).unwrap(), 1, "{name}: {key}");
        }
        drop(sql);
        let named = [test.to_string()];
        let expected_missing: std::collections::HashMap<_, _> = missing.iter().map(|&(key, reason)| {
            ((test.to_string(), key.to_string()), Observed::Missing(reason.into()))
        }).collect();
        let mut before = open().observations_of(&named).unwrap();
        assert_eq!(before.len(), before_len, "{name}: {before:?}");
        before.retain(|_, value| matches!(value, Observed::Missing(_)));
        assert_eq!(before, expected_missing, "{name}");
        let expected = format!("cjin: {test}: a stored record cannot be read ({why}); nothing forgotten for it, and the next prove runs it.");
        let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "flaky machine"]).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{name}: {out:?}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains(message), "{name}: {out:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [expected.as_str()], "{name}: {stderr}");
        if missing.iter().any(|(key, _)| key.is_empty()) {
            for text in [stdout.as_ref(), &stderr.replace(&expected, "")] {
                assert!(!text.split(|c: char| !c.is_alphanumeric()).any(|word| word == "key"), "{name}: {text}");
            }
        }
        let db = open();
        let left = db.observations_of(&named).unwrap();
        assert_eq!(left.len(), missing.len(), "{name}: {left:?}");
        assert_eq!(left, expected_missing, "{name}");
        assert_eq!(db.findings().unwrap().len(), findings, "{name}");
    }
}

#[test]
fn forget_without_because_reports_usage() {
    let fixture = Fixture::new();
    let out = fixture.command().args(["forget", "p:x"]).output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).lines().rfind(|line| !line.is_empty()),
        Some("tool fault: usage; slower path: cjin forget --help")
    );
}

#[test]
fn forget_changes_nothing_without_a_result() {
    let fixture = Fixture::new();
    seed(&fixture, "p:skip", &[("k", "error")], "the runner did not run exactly one test: 1 skipped in 0.01s");
    for (test, remaining) in [("p:skip", 1), ("p:missing", 0)] {
        let out = forget(&fixture, test);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("has no result"), "{out:?}");
        let db = fixture.store();
        assert_eq!(db.observations_of(&[test.to_string()]).unwrap().len(), remaining, "{test}");
        assert!(db.findings().unwrap().is_empty(), "{test}");
    }
}

#[test]
fn forget_clears_the_error_and_leaves_a_skip_beside_it() {
    let fixture = Fixture::new();
    let test = "p:mixed";
    seed(&fixture, test, &[("k", "error"), ("other", "skipped")], "");
    let out = forget(&fixture, test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observations"), "{out:?}");
    let left = fixture.store().observations_of(&[test.to_string()]).unwrap();
    assert_eq!(left.keys().map(|(_, key)| key.as_str()).collect::<Vec<_>>(), ["other"]);
}

#[test]
fn forget_never_combines_results_recorded_for_different_code_into_a_dispute() {
    let fixture = Fixture::new();
    let file = "crates/cjin/Cargo.toml";
    let top = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap().top;
    let now = cjin_rows::blob_id(&std::fs::read(top.join(file)).unwrap());
    let db = fixture.store();
    let test = "p:claimed";
    for (key, hash, outcome) in [("before", "an earlier content", "pass"), ("now", now.as_str(), "fail")] {
        let rows = [cjin_rows::Row::new(cjin_rows::CLAIM, file, hash)];
        let run = SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    drop(db);
    let out = forget(&fixture, test);
    assert_eq!(out.status.code(), Some(4), "a pass of other code and a failure of this code made a dispute: {out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("has a fail"), "{out:?}");
    assert_eq!(fixture.store().observations_of(&[test.to_string()]).unwrap().len(), 2);
}

#[test]
fn forget_needs_every_claim_the_newest_result_carries_before_it_combines_results() {
    let fixture = Fixture::new();
    let top = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap().top;
    let claim = |file: &str| cjin_rows::Row::new(cjin_rows::CLAIM, file, cjin_rows::blob_id(&std::fs::read(top.join(file)).unwrap()));
    let (a, b) = (claim("crates/cjin/Cargo.toml"), claim("crates/cjin-procedure/Cargo.toml"));
    let db = fixture.store();
    let test = "p:wider";
    for (key, rows, outcome) in [("older", vec![a.clone()], "pass"), ("newer", vec![a, b], "fail")] {
        let run = SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    drop(db);
    let out = forget(&fixture, test);
    assert_eq!(out.status.code(), Some(4), "a pass that never saw a file disputed a failure that did: {out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("has a fail"), "{out:?}");
    assert_eq!(fixture.store().observations_of(&[test.to_string()]).unwrap().len(), 2);
}

#[test]
fn forget_clears_every_stored_error_when_the_newest_key_is_unusable() {
    use cjin_store::{Newest, RegistrationIndex};
    let fixture = Fixture::new();
    let repo = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap();
    let claim = |file: &str| cjin_rows::Row::new(cjin_rows::CLAIM, file, cjin_rows::blob_id(&std::fs::read(repo.top.join(file)).unwrap()));
    let db = fixture.store();
    let test = "p:gone";
    for (key, file) in [("old", "crates/cjin/Cargo.toml"), ("new", "crates/cjin-procedure/Cargo.toml")] {
        let rows = [claim(file)];
        let run = SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, &repo.id)).unwrap();
    let gone = "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='p:gone' AND key='new')";
    assert_eq!(sql.execute(gone, []).unwrap(), 1);
    drop(sql);
    let newest = fixture.store().registrations_of(&[test.to_string()]).unwrap().latest_key;
    assert_eq!(newest.get(test), Some(&Newest::Unusable));
    let out = forget(&fixture, test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 2 observations of p:gone"), "{out:?}");
    let said = "cjin: the newest result of p:gone is one Jin cannot read or use (its inputs cannot be read): its result is missing, and an older result never stands in for it.";
    assert_eq!(String::from_utf8_lossy(&out.stderr).lines().filter(|line| *line == said).count(), 1, "{out:?}");
    let db = fixture.store();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
    assert_eq!(db.findings().unwrap().len(), 1);
}

const GOVERNOR: &str = "\n\n\n\n\n\n\n\n\n\n\n\n/// ```\n/// assert_eq!(2 + 2, 4);\n/// ```\npub struct Governor;\n";

fn doc_test_repo() -> (Fixture, tempfile::TempDir, String) {
    use std::{fs, process::Command};

    let fixture = Fixture::new();
    fixture.config("levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['a']\n[[zone]]\nname = 'a'\npaths = ['a']\n[[zone]]\nname = 'b'\npaths = ['b']\n");
    let repo = tempfile::tempdir().unwrap();
    fs::create_dir_all(repo.path().join("a/src")).unwrap();
    fs::create_dir_all(repo.path().join("b")).unwrap();
    fs::write(repo.path().join("a/Cargo.toml"), "[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n").unwrap();
    fs::write(repo.path().join("a/Cargo.lock"), "version = 4\n\n[[package]]\nname = 'a'\nversion = '0.1.0'\n").unwrap();
    for (path, contents) in [("a/src/lib.rs", "pub mod governor;\n"), ("a/src/governor.rs", GOVERNOR), ("b/src.rs", "source"), ("b/notes.txt", "before")] {
        fs::write(repo.path().join(path), contents).unwrap();
    }
    assert!(Command::new("git").current_dir(repo.path()).args(["init", "-q", "-b", "main"]).status().unwrap().success());
    assert!(Command::new("git").current_dir(repo.path()).args(["add", "."]).status().unwrap().success());
    assert!(Command::new("git").current_dir(repo.path()).args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"]).status().unwrap().success());

    let id = cjin_repo_git::open_repo(repo.path()).unwrap().id;
    (fixture, repo, id)
}

#[test]
fn forget_clears_a_stored_doc_test_error_prove_still_answers() {
    use cjin_repo::Repository;
    use cjin_rows::{blob_id, group_row, Row, NODE, WT};
    use std::fs;

    let (fixture, repo, id) = doc_test_repo();
    let governor = format!("{GOVERNOR}\n");
    fs::write(repo.path().join("a/src/governor.rs"), &governor).unwrap();
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    let test = "rs:a/doc/lib::src/governor.rs - governor::Governor (line 13)";
    let members = [Row::new(WT, "a/src/governor.rs", blob_id(governor.as_bytes())), Row::new(WT, "b/src.rs", blob_id(b"source"))];
    let group = group_row("cargo:a/doc/lib", &members);
    let zone_hash = cjin_repo_git::Git.file_states(repo.path()).unwrap().code_hash(&["a".into()]);
    let rows = [group.clone(), Row::new(WT, "b/notes.txt", blob_id(b"before")), Row::new(NODE, "zone:a", zone_hash)];
    db.save_run(&SavedRun {
        test, key: "cargo-v3:k", rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "",
        caller: "test", group: Some(("cargo:a/doc/lib", &group.hash, &members)),
    }).unwrap();
    drop(db);
    fs::write(repo.path().join("b/notes.txt"), "after").unwrap();

    let prove = || {
        let out = fake_command(&fixture).current_dir(repo.path()).env("CARGO_NET_OFFLINE", "true")
            .args(["prove", "--level", "zut", "--zone", "a", "--json"]).output().unwrap();
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"))
    };
    let before = prove();
    assert!(before["tests"].as_array().unwrap().iter().any(|row|
        row["test"] == test && row["answered"] == true && row["outcome"] == "error"), "{before}");
    assert_eq!(before["ran"], 0, "{before}");

    let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "build repaired"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observations"), "stdout: {}", String::from_utf8_lossy(&out.stdout));
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
    drop(db);
    let after = prove();
    assert!(after["tests"].as_array().unwrap().iter().any(|row|
        row["test"] == test && row["answered"] == false && row["outcome"] != "unproven"), "{after}");
    assert!(after["ran"].as_u64().unwrap() > 0, "{after}");
}

#[test]
fn forget_clears_an_error_stored_on_code_that_changed_since() {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    let rows = [Row::new(WT, "a/src/governor.rs", blob_id(GOVERNOR.as_bytes()))];
    db.save_run(&SavedRun {
        test, key: "cargo-v3:k", rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "",
        caller: "test", group: None,
    }).unwrap();
    drop(db);
    std::fs::write(repo.path().join("a/src/governor.rs"), "changed").unwrap();

    let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "build repaired"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observations"), "stdout: {}", String::from_utf8_lossy(&out.stdout));
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
}

#[test]
fn forget_refuses_while_a_pass_holds_beside_an_error_on_other_code() {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    for (key, hash, outcome) in [("cargo-v3:old", blob_id(b"older"), "error"), ("cargo-v3:now", blob_id(GOVERNOR.as_bytes()), "pass")] {
        let rows = [Row::new(WT, "a/src/governor.rs", hash)];
        db.save_run(&SavedRun {
            test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
        }).unwrap();
    }
    drop(db);

    let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "build repaired"]).output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("forget clears only an error or a dispute"), "{out:?}");
    assert_eq!(stderr.lines().rfind(|line| !line.is_empty()), Some("tool fault: not-forgettable; slower path: prove after the change"));
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    let left = db.observations_of(&[test.to_string()]).unwrap();
    assert_eq!(left.values().map(stored).sum::<usize>(), 2);
    assert!(left.contains_key(&(test.to_string(), "cargo-v3:old".to_string())));
    assert!(left.contains_key(&(test.to_string(), "cargo-v3:now".to_string())));
}

#[test]
fn forget_says_once_which_results_it_cannot_read() {
    let (fixture, repo, id) = doc_test_repo();
    let test = "p:unreadable";
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    let ids: Vec<_> = ["first", "second"].iter().map(|key| db.save_run(&SavedRun {
        test, key, rows: &[], duration_ms: 1, platform: "p", outcome: "error", output: "failed", caller: "test", group: None,
    }).unwrap()).collect();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, &id)).unwrap();
    for result in &ids {
        assert_eq!(sql.execute("DELETE FROM outputs WHERE id = ?1", [result]).unwrap(), 1);
    }
    drop(sql);
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    let observations = db.observations_of(&[test.to_string()]).unwrap();
    for seen in observations.values() {
        let Observed::Read(rows) = seen else { panic!("unexpected missing record: {seen:?}") };
        assert!(matches!(cjin_store::counted(rows, |id| db.output_for(id)).unwrap(), cjin_store::Counted::Missing(_)));
    }
    drop(db);
    let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("has no result on this tree; nothing to forget."), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<_> = stderr.lines().filter(|line| line.contains("are ones Jin cannot read or use (their output cannot be read)")).collect();
    assert_eq!(lines.len(), 1, "{stderr}");
    assert!(lines[0].contains(test) && ids.iter().all(|id| lines[0].contains(id)), "{stderr}");
    assert!(!stderr.contains("newest"), "{stderr}");
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert_eq!(db.observations_of(&[test.to_string()]).unwrap().values().map(stored).sum::<usize>(), 2);
}

#[test]
fn forget_names_an_unreadable_result_stored_on_other_code() {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
    let rows = [Row::new(WT, "a/src/governor.rs", blob_id(b"older"))];
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    let result = db.save_run(&SavedRun {
        test, key: "cargo-v3:old", rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "failed",
        caller: "test", group: None,
    }).unwrap();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, &id)).unwrap();
    assert_eq!(sql.execute("DELETE FROM outputs WHERE id = ?1", [&result]).unwrap(), 1);
    drop(sql);

    let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("has no result on this tree; nothing to forget."), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<_> = stderr.lines().filter(|line| line.contains("is one Jin cannot read or use (its output cannot be read)")).collect();
    assert_eq!(lines.len(), 1, "{stderr}");
    assert!(lines[0].contains(test) && lines[0].contains(&result), "{stderr}");
    assert!(!stderr.contains("newest"), "{stderr}");
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert_eq!(db.observations_of(&[test.to_string()]).unwrap().values().map(stored).sum::<usize>(), 1);
}

#[test]
fn forget_clears_a_held_pass_beside_a_held_error_on_the_current_code() {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
    let rows = [Row::new(WT, "a/src/governor.rs", blob_id(GOVERNOR.as_bytes()))];
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    for (key, outcome) in [("cargo-v3:a", "pass"), ("cargo-v3:b", "error")] {
        db.save_run(&SavedRun {
            test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
        }).unwrap();
    }
    drop(db);

    let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "build repaired"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 2 observations"), "{out:?}");
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
    assert_eq!(db.findings().unwrap().len(), 1);
}
