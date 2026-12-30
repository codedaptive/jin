// codechi:test zit
mod support;

use ccsrv_db::OpenMode;
use cjin_rows::{Row, WT};
use cjin_store::{Deadline, FileTime, History, Observation, Observations, RecordTime, RegistrationIndex, SavedRun, Unread, UnreadKind, Unusable, SKIPPED};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::Duration;
use store_memory::Memory;
use support::{both, both_kinds, read, run};

#[test]
fn replaced_in_one_write() {
    both(|db| {
        db.save_runs(&[run("k", "fail", &[]), run("k", "error", &[])], &[]).unwrap();
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[], &[]);
        assert!(result.is_ok(), "replacement should succeed, got {result:?}");
        let ids = result.unwrap();
        assert_eq!(ids.len(), 1, "one id for the saved run");
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations.len(), 1, "only the replaced key should remain");
        assert!(matches!(read(&observations[&("a".into(), "k".into())]).as_slice(),
            [Observation { id, outcome, cjin: None, time: RecordTime::At(_), reason: None, duration_ms: Some(42) }] if id == &ids[0] && outcome == "pass"), "the new pass must replace both older results");
    });
}

#[test]
fn other_code_untouched() {
    both(|db| {
        let ids = db.save_runs(&[
            run("k", "error", &[]),
            run("other", "fail", &[]),
            SavedRun { test: "b", ..run("k", "error", &[]) },
        ], &[]).unwrap();
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[], &[]);
        assert!(result.is_ok(), "replacement should succeed, got {result:?}");
        let saved = result.unwrap();
        assert_eq!(saved.len(), 1, "one id for the saved run");
        let observations = db.observations_of(&["a".into(), "b".into()]).unwrap();
        assert_eq!(observations.len(), 3, "only the three seeded test/key pairs should remain");
        for (test, key, id, outcome) in [
            ("a", "k", &saved[0], "pass"),
            ("a", "other", &ids[1], "fail"),
            ("b", "k", &ids[2], "error"),
        ] {
            assert!(matches!(read(&observations[&(test.into(), key.into())]).as_slice(),
                [Observation { id: found, outcome: result, cjin: None, time: RecordTime::At(_), reason: None, duration_ms: Some(42) }]
                    if found == id && result == outcome), "unexpected results for {test}/{key}");
        }
    });
}

#[test]
fn kept_ids_stand_beside_a_later_replace() {
    both(|db| {
        let a = db.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[], &[]).unwrap();
        let b = db.save_runs_replacing(&[run("k", "fail", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &a, &[]).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k".into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![a[0].clone(), b[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "the kept result must stand beside the later replacement");
    });
}

#[test]
fn skip_forgets_older_pass_keeps_failure() {
    both(|db| {
        let old = db.save_runs(&[run("k", "pass", &[]), run("k", "fail", &[])], &[]).unwrap();
        let s = db.save_runs_replacing(&[run("k", SKIPPED, &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[], &[]).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k".into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![old[1].clone(), s[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "the skip must replace the pass but retain the failure");
    });
}

#[test]
fn replacement_forgetting_uses_runner_kind() {
    for (name, configured_save, expected_outcome, keeps_failure) in [
        ("swift kind", true, "skipped", true),
        ("undeclared", false, "error", false),
    ] {
        both_kinds(|plain, configured| {
            let old = plain.save_runs(&[SavedRun { test: "sw:a", ..run("k", "fail", &[]) }], &[]).unwrap();
            let store = if configured_save { configured } else { plain };
            let saved = store.save_runs_replacing(
                &[SavedRun { test: "sw:a", output: "the test was skipped when run, so it proves nothing", ..run("k", "error", &[]) }],
                "swift-run", "", &[], &[("sw:a".into(), vec!["k".into()])], &[], &[],
            ).unwrap();
            let observations = plain.observations_of(&["sw:a".into()]).unwrap();
            let rows = read(&observations[&("sw:a".into(), "k".into())]);
            assert_eq!(rows.iter().any(|row| row.id == old[0]), keeps_failure, "{name}");
            assert_eq!(rows.len(), if keeps_failure { 2 } else { 1 }, "{name}");
            assert!(rows.iter().any(|row| row.id == saved[0] && row.outcome == expected_outcome), "{name}");
        });
    }
}

#[test]
fn skip_on_one_key_keeps_its_failure_when_another_key_passes() {
    both(|db| {
        let old = db.save_runs(&[run("k1", "fail", &[])], &[]).unwrap();
        let saved = db.save_runs_replacing(
            &[run("k1", SKIPPED, &[]), run("k2", "pass", &[])],
            "cargo", "crates/a", &[],
            &[("a".into(), vec!["k1".into(), "k2".into()])], &[], &[],
        ).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k1".into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![old[0].clone(), saved[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "k1 must keep its old failure and new skip");
    });
}

#[test]
fn pass_on_one_key_forgets_its_failure_when_another_key_skips() {
    both(|db| {
        db.save_runs(&[run("k1", "fail", &[])], &[]).unwrap();
        let saved = db.save_runs_replacing(
            &[run("k1", "pass", &[]), run("k2", SKIPPED, &[])],
            "cargo", "crates/a", &[],
            &[("a".into(), vec!["k1".into(), "k2".into()])], &[], &[],
        ).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k1".into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![saved[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "k1 must contain only its new pass");
    });
}

#[test]
fn replaced_key_without_a_run_is_forgotten_and_unreplaced_key_stands() {
    both(|db| {
        let old = db.save_runs(&[run("k1", "fail", &[]), run("k3", "fail", &[])], &[]).unwrap();
        let saved = db.save_runs_replacing(
            &[run("k2", SKIPPED, &[])],
            "cargo", "crates/a", &[],
            &[("a".into(), vec!["k1".into(), "k2".into()])], &[], &[],
        ).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        for (key, mut expected) in [
            ("k1", vec![]),
            ("k2", vec![saved[0].clone()]),
            ("k3", vec![old[1].clone()]),
        ] {
            let mut actual: Vec<_> = observations.get(&("a".into(), key.into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
            actual.sort();
            expected.sort();
            assert_eq!(actual, expected, "unexpected observations for {key}");
        }
    });
}

#[test]
fn failed_save_keeps_the_old() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let key = [(String::from("cargo:crates/a"), String::from("crates/a/tests/t.rs"))];
    let times = |duration_ms| [FileTime { source: "cargo:crates/a", file: "crates/a/tests/t.rs", duration_ms }];
    let old_id = db.save_run(&run("k", "fail", &[]), &times(17)).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse_outputs BEFORE INSERT ON outputs BEGIN SELECT RAISE(ABORT, 'replacing refused'); END;").unwrap();
    let result = db.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[], &times(0));
    assert!(matches!(&result, Err(error) if error.contains("replacing refused")),
        "replacement must fail at the output write with replacing refused, got {result:?}");
    sql.execute_batch("DROP TRIGGER refuse_outputs;").unwrap();
    drop(db);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let observations = db.observations_of(&["a".into()]).unwrap();
    assert_eq!(observations.len(), 1, "the failed replacement must leave only the old key");
    assert!(matches!(read(&observations[&("a".into(), "k".into())]).as_slice(),
        [Observation { id, outcome, cjin: None, time: RecordTime::At(_), reason: None, duration_ms: Some(42) }] if id == &old_id && outcome == "fail"), "the failed replacement must preserve the old fail and save nothing new");

    assert_eq!(db.file_times_of(&key).unwrap().get(&key[0]), Some(&17));

    let mem = Memory::default();
    let old_id = mem.save_run(&run("k", "fail", &[]), &times(17)).unwrap();
    let mem = mem.with_deadline(Deadline::new(Duration::ZERO));
    assert!(mem.start_call(&support::start(1, 1, "/work")).is_ok() && mem.hold_answered(&[], &[], &[]).is_ok());
    let mem = mem.with_deadline(Deadline::new(Deadline::DEFAULT));
    let result = mem.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[], &times(0));
    assert!(result.as_ref().err().and_then(|e| Unusable::of(e)).is_some(),
        "a replacing save on an unusable memory store must refuse as unusable, got {result:?}");
    let reopened = mem.reopen();
    let observations = reopened.observations_of(&["a".into()]).unwrap();
    assert!(matches!(read(&observations[&("a".into(), "k".into())]).as_slice(), [row] if row.id == old_id && row.outcome == "fail"));
    assert_eq!(reopened.file_times_of(&key).unwrap().get(&key[0]), Some(&17));
}

#[test]
fn an_unreadable_replaced_link_digest_sweeps_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    db.save_run(&run("k", "pass", &[Row::new(WT, "f", "f")]), &[]).unwrap();

    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE input_links SET digest = X'00' WHERE scope='test' AND owner='a' AND key='k'", []).unwrap(), 1);
    sql.execute("INSERT INTO input_sets (digest, members) VALUES ('', '[]')", []).unwrap();
    sql.execute("INSERT INTO input_members (digest, position) VALUES ('', 0)", []).unwrap();
    drop(sql);

    db.save_run(&run("k", "pass", &[Row::new(WT, "g", "g")]), &[]).unwrap();
    assert_eq!(db.unread_calls(), vec![Unread {
        kind: UnreadKind::InputRecord, name: "a".into(), reason: "its digest cannot be read".into(),
    }]);

    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_sets WHERE digest = ''", [], |row| row.get(0)).unwrap(), 1);
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_members WHERE digest = ''", [], |row| row.get(0)).unwrap(), 1);
}

#[test]
fn saving_past_a_damaged_newest_receipt_names_and_preserves_it() {
    use cjin_store::{Receipt, Receipts};

    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let a = Receipt::new("zone:a".into(), "zut".into(), "cA".into(), Default::default(), Default::default(), vec![], vec![]).unwrap();
    let b = Receipt::new("zone:a".into(), "zut".into(), "cB".into(), Default::default(), Default::default(), vec![], vec![]).unwrap();
    db.save_receipt(&a).unwrap();
    let b_id = db.save_receipt(&b).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE receipt_states SET id=X'ff' WHERE id=?1", [&b_id]).unwrap(), 1);
    let call = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    assert!(call.save_receipt(&a).is_ok());
    let unread = call.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "zone:a zut ?");
    assert_eq!(unread[0].reason, "its file states cannot be read");
    assert_eq!(unread[0].to_string(), "zone:a zut ?: a receipt Jin cannot read (its file states cannot be read); it is missing");
    assert_eq!(call.latest_receipt("zone:a", "zut").unwrap(), Some(a));
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM receipt_states WHERE node='zone:a'", [], |row| row.get(0)).unwrap(), 2);
}

#[test]
fn saving_a_receipt_again_names_and_leaves_its_damaged_record() {
    use cjin_receipt::HeldTest;
    use cjin_store::{Receipt, Receipts};

    let mut failed = Vec::new();
    for (case, setup, damage, name, reason) in [
        ("states row absent", "", "DELETE FROM receipt_states WHERE id=?1", "zone:a zut c1", "it has no file states"),
        ("complete seven", "", "UPDATE receipt_states SET complete=7 WHERE id=?1", "zone:a zut c1", "its complete flag cannot be read"),
        ("complete blob", "", "UPDATE receipt_states SET complete=X'ff' WHERE id=?1", "zone:a zut c1", "its complete flag cannot be read"),
        ("code blob", "", "UPDATE receipts SET code=X'ff' WHERE id=?1", "zone:a zut ?", "its code cannot be read"),
        ("level null", "CREATE TABLE damaged AS SELECT * FROM receipts; DROP TABLE receipts; ALTER TABLE damaged RENAME TO receipts;", "UPDATE receipts SET level=NULL WHERE id=?1", "zone:a ? c1", "it has no level"),
        ("tests json", "", "UPDATE receipts SET tests='not json' WHERE id=?1", "zone:a zut c1", "its tests cannot be parsed"),
        ("files json", "", "UPDATE receipt_states SET files='[' WHERE id=?1", "zone:a zut c1", "its files cannot be parsed"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let result = db.save_run(&run("k", "pass", &[]), &[]).unwrap();
            let receipt = Receipt {
                node: "zone:a".into(), level: "zut".into(), code: "c1".into(),
                files: [("f".into(), "h".into())].into(), outside: Default::default(),
                tests: vec![HeldTest { test: "a".into(), result, outcome: "pass".into() }],
                children: vec![], complete: true,
            };
            let id = db.save_receipt(&receipt).unwrap();
            drop(db);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            sql.execute_batch(setup).unwrap();
            assert_eq!(sql.execute(damage, [&id]).unwrap(), 1, "{case}");
            drop(sql);
            let call = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            assert_eq!(call.save_receipt(&receipt), Ok(id.clone()), "{case}: save");
            assert_eq!(call.receipt(&id).unwrap(), None, "{case}: receipt");
            assert_eq!(call.receipt_for("zone:a", "zut", "c1").unwrap(), None, "{case}: receipt_for");
            let unread = call.unread_calls();
            assert_eq!(unread.len(), 1, "{case}: {unread:?}");
            assert_eq!(unread[0].name, name, "{case}");
            assert_eq!(unread[0].reason, reason, "{case}");
            assert_eq!(unread[0].to_string(), format!("{name}: a receipt Jin cannot read ({reason}); it is missing"), "{case}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
