// codechi:test zit
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_receipt::{HeldTest, Receipt};
use cjin_store::{BuildReads, CallerEnv, History, Newest, Observations, Receipts, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{both, run};

fn proof(result: &str, code: &str) -> Receipt {
    receipt("repo", "zut", "a", result, code, &[])
}

fn receipt(node: &str, level: &str, test: &str, result: &str, code: &str, children: &[&str]) -> Receipt {
    Receipt::new(
        node.into(), level.into(), code.into(),
        [("a.rs".to_string(), code.to_string())].into(), [("/data/x".to_string(), "9".to_string())].into(),
        vec![HeldTest { test: test.into(), result: result.into(), outcome: "pass".into() }],
        children.iter().map(|c| (c.to_string(), "pass".to_string())).collect(),
    ).unwrap()
}

#[test]
fn a_result_that_did_not_pass_removes_every_receipt_that_stood_on_it_and_above() {
    both(|db| {
        let ids = db.save_runs(&[run("k", "pass", &[]), SavedRun { test: "b", ..run("k", "pass", &[]) }]).unwrap();
        let zut = db.save_receipt(&receipt("zone:z", "zut", "a", &ids[0], "h", &[])).unwrap();
        let zit = db.save_receipt(&receipt("zone:z", "zit", "b", &ids[1], "h", &[&zut])).unwrap();
        let top = db.save_receipt(&receipt("repo", "rit", "c", "r", "h", &[&zit])).unwrap();
        let other = db.save_receipt(&receipt("zone:y", "zut", "b", &ids[1], "h", &[])).unwrap();
        db.save_runs(&[run("other", "fail", &[])]).unwrap();
        for gone in [&zut, &zit, &top] {
            assert_eq!(db.receipt(gone).unwrap(), None);
        }
        assert_eq!(db.receipt_for("zone:z", "zut", "h").unwrap(), None);
        assert!(db.receipt(&other).unwrap().is_some());
        assert_eq!(db.latest_receipt("zone:z", "zit").unwrap(), None);
    });
}

#[test]
fn receipt_commit_preserves_config_env_and_commits() {
    for (case, config, commit, refused, expected_config) in [
        ("initial", Some("cfg1"), Some("c1"), false, Some("cfg1")),
        ("drop digest", None, None, false, None),
        ("keep commit", Some("cfg2"), None, false, Some("cfg2")),
        ("refused", Some("cfg2"), Some("c2"), true, Some("cfg1")),
    ] {
        both(|db| {
            let receipt = proof("one", "a");
            let env: CallerEnv = [("A".into(), cjin_store::CallerEnvValue::Digest("d1".into()))].into();
            let bad_env: CallerEnv = [("A=B".into(), cjin_store::CallerEnvValue::Digest("d2".into()))].into();
            let id = db.save_receipt_with_commit(&receipt, &env, Some("cfg1"), Some("c1")).unwrap();
            assert_eq!(id, receipt.id(), "{case}");
            if case == "keep commit" {
                assert_eq!(db.save_receipt_with_commit(&receipt, &env, None, Some("c1")), Ok(id.clone()));
                assert_eq!(db.config_digest_of_receipt(&id), Ok(None));
            }
            let result = db.save_receipt_with_commit(&receipt, if refused { &bad_env } else { &env }, config, commit);
            if refused {
                assert!(matches!(&result, Err(error) if error.starts_with(cjin_store::REFUSED_RECEIPT)), "{case}: {result:?}");
            } else {
                assert_eq!(result, Ok(id.clone()), "{case}");
            }
            assert_eq!(db.caller_env_of_receipt(&id), Ok(Some(env)), "{case}");
            assert_eq!(db.config_digest_of_receipt(&id), Ok(expected_config.map(String::from)), "{case}");
            assert_eq!(db.receipt_commits_of("repo", "zut"), Ok(vec![(id, Some("c1".into()))]), "{case}");
        });
    }
}

#[test]
fn receipt_commit_keeps_each_commit_in_newest_write_order() {
    both(|db| {
        let first = proof("one", "a");
        let first_id = db.save_receipt_with_commit(&first, &CallerEnv::new(), None, Some("c1")).unwrap();
        db.save_receipt_with_commit(&first, &CallerEnv::new(), None, Some("c2")).unwrap();
        let second_id = db.save_receipt_with_commit(&proof("two", "b"), &CallerEnv::new(), None, Some("c1")).unwrap();
        db.save_receipt_with_commit(&first, &CallerEnv::new(), None, Some("c1")).unwrap();
        db.save_receipt_with_commit(&first, &CallerEnv::new(), None, None).unwrap();
        db.save_receipt(&first).unwrap();
        db.save_receipt_with_commit(&first, &CallerEnv::new(), None, None).unwrap();
        for (node, level) in [("other", "zut"), ("repo", "zit")] {
            db.save_receipt_with_commit(&receipt(node, level, "a", "one", "a", &[]), &CallerEnv::new(), None, Some("outside")).unwrap();
        }
        assert_eq!(db.receipt_commits_of("repo", "zut").unwrap(), vec![
            (second_id, Some("c1".into())),
            (first_id.clone(), Some("c2".into())),
            (first_id, Some("c1".into())),
        ]);
    });
}

#[test]
fn receipt_commit_old_saves_have_no_commit_and_follow_committed_saves() {
    both(|db| {
        let plain_id = db.save_receipt(&proof("old", "old")).unwrap();
        let env_id = db.save_receipt_with_commit(&proof("env", "env"), &CallerEnv::new(), None, None).unwrap();
        assert_eq!(db.receipt_commits_of("repo", "zut").unwrap(), vec![
            (env_id.clone(), None),
            (plain_id.clone(), None),
        ]);
        let committed_id = db.save_receipt_with_commit(&proof("new", "new"), &CallerEnv::new(), None, Some("c1")).unwrap();
        assert_eq!(db.receipt_commits_of("repo", "zut").unwrap(), vec![
            (committed_id, Some("c1".into())),
            (env_id, None),
            (plain_id, None),
        ]);
    });
}

#[test]
fn receipt_commit_removal_follows_receipt_removal() {
    both(|db| {
        let ids = db.save_runs(&[
            run("k", "pass", &[]),
            SavedRun { test: "b", ..run("k", "pass", &[]) },
        ]).unwrap();
        let removed = receipt("zone:z", "zut", "a", &ids[0], "removed", &[]);
        let removed_id = db.save_receipt_with_commit(
            &removed,
            &CallerEnv::new(), None,
            Some("gone"),
        ).unwrap();
        let survivor_id = db.save_receipt_with_commit(
            &receipt("zone:z", "zut", "b", &ids[1], "survivor", &[]),
            &CallerEnv::new(), None,
            Some("kept"),
        ).unwrap();
        db.save_runs(&[run("other", "fail", &[])]).unwrap();
        assert_eq!(db.receipt_commits_of("zone:z", "zut").unwrap(), vec![
            (survivor_id.clone(), Some("kept".into())),
        ]);
        assert_eq!(db.receipt(&removed_id).unwrap(), None);
        db.save_receipt(&removed).unwrap();
        assert_eq!(db.receipt_commits_of("zone:z", "zut").unwrap(), vec![
            (survivor_id, Some("kept".into())),
            (removed_id, None),
        ]);
    });
}

#[test]
fn receipt_commit_prune_drops_the_commit_and_a_later_plain_save_reads_none() {
    both(|db| {
        let receipts = [
            receipt("repo", "zut", "a", "one", "code1", &[]),
            receipt("repo", "zut", "a", "two", "code2", &[]),
            receipt("repo", "zut", "a", "three", "code3", &[]),
            receipt("repo", "zut", "a", "four", "code4", &[]),
            receipt("repo", "zut", "a", "five", "code5", &[]),
            receipt("repo", "zut", "a", "six", "code6", &[]),
        ];
        let ids: Vec<_> = receipts.iter().zip(["c1", "c2", "c3", "c4", "c5", "c6"]).map(|(receipt, commit)| {
            db.save_receipt_with_commit(receipt, &CallerEnv::new(), None, Some(commit)).unwrap()
        }).collect();
        for _ in 0..3 {
            db.prune(&support::prune()).unwrap();
            if db.receipt(&ids[0]).unwrap().is_none() {
                break;
            }
        }
        assert_eq!(db.receipt(&ids[0]).unwrap(), None);
        assert_eq!(db.receipt_commits_of("repo", "zut").unwrap(), vec![
            (ids[5].clone(), Some("c6".into())),
            (ids[4].clone(), Some("c5".into())),
            (ids[3].clone(), Some("c4".into())),
            (ids[2].clone(), Some("c3".into())),
            (ids[1].clone(), Some("c2".into())),
        ]);
        db.save_receipt(&receipts[0]).unwrap();
        assert_eq!(db.receipt_commits_of("repo", "zut").unwrap(), vec![
            (ids[5].clone(), Some("c6".into())),
            (ids[4].clone(), Some("c5".into())),
            (ids[3].clone(), Some("c4".into())),
            (ids[2].clone(), Some("c3".into())),
            (ids[1].clone(), Some("c2".into())),
            (ids[0].clone(), None),
        ]);
    });
}

#[test]
fn a_skipped_result_is_never_a_failure() {
    both(|db| {
        let pass = db.save_run(&run("k", "pass", &[])).unwrap();
        let id = db.save_receipt(&proof(&pass, "h")).unwrap();
        db.save_runs(&[
            run("k", cjin_store::SKIPPED, &[]),
            SavedRun { test: "a_fail", ..run("k", "fail", &[]) },
        ]).unwrap();
        assert!(db.receipt(&id).unwrap().is_some());
        assert_eq!(db.unsettled_among(&["a".into()]).unwrap(), ["a_fail".into()].into());
        assert!(db.save_receipt(&proof(&pass, "other")).is_ok());
    });
}

#[test]
fn a_receipt_on_a_disputed_result_or_a_missing_receipt_below_is_refused() {
    both(|db| {
        let ids = db.save_runs(&[run("k", "pass", &[])]).unwrap();
        let below = receipt("zone:z", "zut", "a", &ids[0], "h", &[]);
        let missing = db.save_receipt(&receipt("zone:z", "zit", "a", &ids[0], "h", &[&below.id()])).unwrap_err();
        assert!(missing.starts_with(cjin_store::REFUSED_RECEIPT) && missing.contains("no longer holds"), "{missing}");
        db.save_runs(&[run("k", "fail", &[])]).unwrap();
        let disputed = db.save_receipt(&below).unwrap_err();
        assert!(disputed.starts_with(cjin_store::REFUSED_RECEIPT) && disputed.contains("a is disputed"), "{disputed}");
        db.forget_test("a", &["k".into()]).unwrap();
        let ids = db.save_runs(&[run("k", "pass", &[])]).unwrap();
        db.save_receipt(&receipt("zone:z", "zut", "a", &ids[0], "h", &[])).unwrap();
    });
}

#[test]
fn an_error_with_unreadable_output_takes_no_part_in_a_dispute() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let error = db.save_run(&run("k", "error", &[])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE outputs SET text=X'00ff' WHERE id=?1", [&error]).unwrap(), 1);
    let pass = db.save_run(&run("k", "pass", &[])).unwrap();
    let receipt = proof(&pass, "h");
    let id = db.save_receipt(&receipt).unwrap();
    assert_eq!(db.receipt(&id).unwrap(), Some(receipt.clone()));
    assert_eq!(db.receipt_for("repo", "zut", "h").unwrap(), Some(receipt));
}

#[test]
fn a_receipt_keeps_what_it_stands_for() {
    both(|db| {
        let mut whole = proof("one", "hash");
        whole.complete = true;
        let id = db.save_receipt(&whole).unwrap();
        assert!(db.receipt(&id).unwrap().unwrap().complete);
        let part = db.save_receipt(&proof("two", "hash")).unwrap();
        assert!(!db.receipt(&part).unwrap().unwrap().complete);
    });
}

#[test]
fn receipts_keep_the_newest_exact_match_with_their_file_and_outside_hashes() {
    both(|db| {
        assert_eq!(db.receipt("missing").unwrap(), None);
        assert_eq!(db.latest_receipt("repo", "zut").unwrap(), None);
        let first = proof("one", "hash");
        let id = db.save_receipt(&first).unwrap();
        assert_eq!(id, first.id());
        assert_eq!(db.receipt_for("repo", "zut", "hash").unwrap().as_ref(), Some(&first));
        for (node, level, code) in [("zone", "zut", "hash"), ("repo", "zit", "hash"), ("repo", "zut", "old")] {
            assert_eq!(db.receipt_for(node, level, code).unwrap(), None);
        }
        let newest = proof("two", "hash");
        let next = db.save_receipt(&newest).unwrap();
        assert_ne!(next, id);
        assert_eq!(db.save_receipt(&first).unwrap(), id);
        assert_eq!(db.receipt(&id).unwrap(), Some(first));
        assert_eq!(db.receipt(&next).unwrap().as_ref(), Some(&newest));
        assert_eq!(db.receipt_for("repo", "zut", "hash").unwrap().as_ref(), Some(&newest));
        let other = proof("three", "other");
        db.save_receipt(&other).unwrap();
        let latest = db.latest_receipt("repo", "zut").unwrap().unwrap();
        assert_eq!(latest, other);
        assert_eq!(latest.files["a.rs"], "other");
        assert_eq!(latest.outside["/data/x"], "9");
        assert_eq!(db.latest_receipt("repo", "zit").unwrap(), None);
    });
}

#[test]
fn history_is_scoped_to_named_tests() {
    both(|db| {
        let rows = [cjin_rows::Row::new("wt", "file", "hash")];
        db.save_runs(&[
            run("key", "pass", &rows),
            SavedRun { test: "b", ..run("other", "fail", &[]) },
            SavedRun { test: "c", ..run("key", "pass", &[]) },
        ]).unwrap();
        let tests = ["a".into(), "b".into(), "missing".into()];
        let observed = db.observations_of(&tests).unwrap();
        assert_eq!(observed.len(), 2);
        assert_eq!(observed[&("a".into(), "key".into())][0].outcome, "pass");
        assert_eq!(observed[&("b".into(), "other".into())][0].outcome, "fail");
        let regs = db.registrations_of(&tests).unwrap();
        assert_eq!(regs.by_test.len(), 2);
        assert_eq!(*regs.by_test["a"]["key"], rows);
        assert!(regs.by_test["b"]["other"].is_empty());
        assert_eq!(regs.duration_ms, [("a".into(), 42), ("b".into(), 42)].into());
        assert_eq!(regs.latest_key, [
            ("a".into(), Newest::Usable("key".into())),
            ("b".into(), Newest::Usable("other".into())),
        ].into());
        assert!(db.observations_of(&[]).unwrap().is_empty());
        assert!(db.registrations_of(&[]).unwrap().by_test.is_empty());
    });
}

#[test]
fn an_unreadable_record_is_skipped_and_replaced_on_the_same_handle() {
    for (table, column) in [
        ("receipts", "tests"), ("receipts", "children"),
        ("receipt_states", "files"), ("receipt_states", "outside"),
        ("findings", "files"), ("crate_builds", "reads"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", Write).unwrap();
        let rows = vec![cjin_rows::Row::new("wt", "file", "hash")];
        let receipt = proof("one", "hash");
        let save = || match table {
            "findings" => db.save_pending("a", "changed", &rows),
            "crate_builds" => db.save_build_reads("unit", "artifact", &rows),
            _ => db.save_receipt(&receipt).map(|_| ()),
        };
        save().unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute(&format!("UPDATE {table} SET {column}='['"), []).unwrap(), 1);
        for restored in [false, true] {
            if restored {
                assert!(db.observations_of(&["a".into()]).is_ok());
                save().unwrap();
            }
            match table {
                "findings" => assert_eq!(db.pending_of(&["a".into()]).unwrap().remove("a"),
                    restored.then(|| ("changed".into(), rows.clone()))),
                "crate_builds" => assert_eq!(db.build_reads("unit", "artifact"), Ok(restored.then(|| rows.clone()))),
                _ => {
                    let expected = Ok(restored.then(|| receipt.clone()));
                    assert_eq!(db.receipt(&receipt.id()), expected, "{table}.{column}");
                    assert_eq!(db.receipt_for("repo", "zut", "hash"), expected, "{table}.{column}");
                    if table == "receipt_states" {
                        assert_eq!(db.latest_states("repo", "zut").unwrap().map(|s| (s.files, s.outside)),
                            restored.then(|| (receipt.files.clone(), receipt.outside.clone())));
                    }
                }
            }
        }
    }
}

#[test]
fn version_two_changes_only_on_a_writing_open() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let result = db.save_run(&run("key", "pass", &[])).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("DROP TABLE receipts;
        CREATE TABLE claims(kind TEXT PRIMARY KEY, pid INTEGER, time INTEGER);
        CREATE TABLE recordings(platform TEXT PRIMARY KEY, tests INTEGER, completed INTEGER);
        CREATE TABLE imports(test TEXT, key TEXT, edges TEXT, PRIMARY KEY(test, key));
        UPDATE _storagekit_migrations SET version=2 WHERE kit_id='ccjin';").unwrap();
    let count = |query| sql.query_row::<i64, _, _>(query, [], |row| row.get(0)).unwrap();
    let version = "SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'";
    let obsolete = "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('claims','recordings','imports')";
    let receipt = proof(&result, "hash");
    for mode in [ReadOnly, Write] {
        let db = open_store(dir.path(), "proof", mode).unwrap();
        assert_eq!(db.observations_of(&["a".into()]).unwrap()[&("a".into(), "key".into())][0].id, result);
        assert_eq!(db.receipt(&receipt.id()).unwrap(), None);
        assert_eq!(db.receipt_for("repo", "zut", "hash").unwrap(), None);
        if mode == ReadOnly {
            assert_eq!(count(version), 2);
            assert_eq!(count(obsolete), 3);
            assert_eq!(count("SELECT count(*) FROM sqlite_master WHERE name='receipts'"), 0);
        } else {
            assert_eq!(count(version), 10);
            assert_eq!(count(obsolete), 0);
            db.save_receipt(&receipt).unwrap();
            db.save_receipt(&receipt).unwrap();
            assert_eq!(count("SELECT count(*) FROM receipts"), 1);
        }
    }
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert_eq!(reader.receipt(&receipt.id()).unwrap(), Some(receipt));
}

#[test]
fn r41_opening_an_older_database_drops_its_receipts_and_keeps_its_results() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let result = db.save_run(&run("key", "pass", &[])).unwrap();
    let receipt = proof(&result, "hash");
    db.save_receipt(&receipt).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=5 WHERE kit_id='ccjin';").unwrap();
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert_eq!(reader.receipt(&receipt.id()).unwrap(), None, "an older database's receipt was read");
    assert_eq!(reader.latest_receipt("repo", "zut").unwrap(), None);
    drop(reader);
    let db = open_store(dir.path(), "proof", Write).unwrap();
    assert_eq!(db.receipt(&receipt.id()).unwrap(), None);
    assert_eq!(db.observations_of(&["a".into()]).unwrap()[&("a".into(), "key".into())][0].id, result);
    let count = |table: &str| sql.query_row::<i64, _, _>(&format!("SELECT count(*) FROM {table}"), [], |row| row.get(0)).unwrap();
    for table in ["receipts", "receipt_states", "receipt_tests", "receipt_children"] {
        assert_eq!(count(table), 0, "{table} kept rows");
    }
    db.save_receipt(&receipt).unwrap();
    assert_eq!(db.receipt(&receipt.id()).unwrap(), Some(receipt));
}

#[test]
fn receipt_commit_a_leftover_row_under_a_missing_receipt_is_not_read_or_inherited() {
    for (name, commit, plain, expected) in [
        ("no commit", None, false, None),
        ("plain save", None, true, None),
        ("new commit", Some("c2"), false, Some("c2")),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", Write).unwrap();
        let result = db.save_run(&run("key", "pass", &[])).unwrap();
        let receipt = proof(&result, "hash");
        let id = receipt.id();
        drop(db);
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute(
            "INSERT INTO receipt_commits (receipt, commit_id, node, level, sequence) VALUES (?1, 'old', 'repo', 'zut', 1)",
            [&id],
        ).unwrap();
        drop(sql);
        let db = open_store(dir.path(), "proof", Write).unwrap();
        assert_eq!(db.receipt_commits_of("repo", "zut"), Ok(vec![]), "{name}");
        if plain {
            db.save_receipt(&receipt).unwrap();
        } else {
            db.save_receipt_with_commit(&receipt, &CallerEnv::new(), None, commit).unwrap();
        }
        assert_eq!(db.receipt_commits_of("repo", "zut"), Ok(vec![(id, expected.map(String::from))]), "{name}");
    }
}

#[test]
fn receipt_commit_an_older_store_reads_its_receipts_with_no_commit() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let result = db.save_run(&run("key", "pass", &[])).unwrap();
    let receipt = proof(&result, "hash");
    let id = db.save_receipt_with_commit(&receipt, &CallerEnv::new(), None, Some("c1")).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=9 WHERE kit_id='ccjin';").unwrap();
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert_eq!(reader.receipt_commits_of("repo", "zut").unwrap(), vec![(id, None)]);
}

#[test]
fn r41_receipts_are_dropped_in_the_step_that_records_the_new_version() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let result = db.save_run(&run("key", "pass", &[])).unwrap();
    let receipt = proof(&result, "hash");
    db.save_receipt(&receipt).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=6 WHERE kit_id='ccjin';
        CREATE TRIGGER interrupt BEFORE DELETE ON receipt_states BEGIN SELECT RAISE(ABORT, 'interrupted'); END;").unwrap();
    let count = |query: &str| sql.query_row::<i64, _, _>(query, [], |row| row.get(0)).unwrap();
    let version = "SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'";
    assert!(open_store(dir.path(), "proof", Write).is_err(), "the interrupted step was not refused");
    assert_eq!(count(version), 6, "the new version was recorded without its receipts dropped");
    assert_eq!(count("SELECT count(*) FROM receipts"), 1, "the interrupted step dropped part of the receipts");
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert_eq!(reader.receipt(&receipt.id()).unwrap(), None, "an older database's receipt was read");
    drop(reader);
    sql.execute_batch("DROP TRIGGER interrupt;").unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    assert_eq!(count(version), 10);
    assert_eq!(count("SELECT count(*) FROM receipts"), 0);
    assert_eq!(db.receipt(&receipt.id()).unwrap(), None);
    assert_eq!(db.observations_of(&["a".into()]).unwrap()[&("a".into(), "key".into())][0].id, result);
}

#[test]
fn unsettled_among_names_each_test_of_the_prefixes_holding_a_result_not_forgotten_that_is_not_a_pass() {
    both(|db| {
        db.save_runs(&[
            run("k", "pass", &[]), SavedRun { test: "b", ..run("k", "fail", &[]) }, SavedRun { test: "c", ..run("k", "error", &[]) },
            SavedRun { test: "d", ..run("k", "fail", &[]) },
        ]).unwrap();
        db.forget_test("d", &["k".to_string()]).unwrap();
        let names: Vec<String> = db.unsettled_among(&["".to_string()]).unwrap().into_iter().collect();
        assert_eq!(names, ["b", "c"]);
        let names: Vec<String> = db.unsettled_among(&["b".to_string(), "d".to_string()]).unwrap().into_iter().collect();
        assert_eq!(names, ["b"], "a test outside the prefixes was read");
        assert!(db.unsettled_among(&[]).unwrap().is_empty());
    });
}

/// Ruling 86 (trial 4, item 1): thousands of prefixes, as a zone of 2,000 paths gives, are asked in bounded queries;
/// one query naming them all was refused ("Expression tree is too large").
#[test]
fn r86_unsettled_among_takes_any_number_of_prefixes() {
    both(|db| {
        db.save_runs(&[SavedRun { test: "py:tests/t1999.py::test", ..run("k", "fail", &[]) }]).unwrap();
        let prefixes: Vec<String> = (0..2000).flat_map(|n| [format!("py:tests/t{n}.py/"), format!("py:tests/t{n}.py::")]).collect();
        let names: Vec<String> = db.unsettled_among(&prefixes).unwrap().into_iter().collect();
        assert_eq!(names, ["py:tests/t1999.py::test"]);
    });
}
