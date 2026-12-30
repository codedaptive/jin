// codechi:test zit
mod support;
use ccsrv_db::OpenMode::Write;
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, WT};
use cjin_store::{CallKind, FirstCommit, History, Holder, Live, Observations, Prune, Receipts, Store, Unusable};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::{Duration, Instant, SystemTime};
use support::{both_handles_inspected, both_handles_timed, both_latched_handles, prune, run, start};

fn holder(folder: &str, results: Vec<String>, listings: Vec<(String, String)>) -> Holder {
    Holder { folder: folder.into(), commit: None, results, receipts: vec![], listings }
}

fn live(folder: &str) -> Prune {
    Prune { live: Some(Live { folders: vec![folder.into()], commits: vec![] }), ..prune() }
}

#[test]
fn unreadable_holds_do_not_prevent_readable_holds_from_settling() {
    let dir = tempfile::tempdir().unwrap();
    let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let other = open_store(dir.path(), "proof", "proof", Write).unwrap();
    call.start_call(&start(1, 1, "/work/a")).unwrap();
    let kept = call.save_run(&run("kept", "pass", &[]), &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let name: String = sql.query_row("SELECT name FROM holds WHERE holder='call' AND what='written'", [], |row| row.get(0)).unwrap();
    for statement in [
        "INSERT INTO holds (holder,name,what,id,serial) VALUES ('call',?1,'result',X'ff',(SELECT max(serial)+1 FROM holds))",
        "INSERT INTO holds (holder,name,what,id,serial) VALUES ('call',?1,'listing','not json',(SELECT max(serial)+1 FROM holds))",
        "INSERT INTO holds (holder,name,what,id,serial) VALUES ('call',?1,X'ff','unused',(SELECT max(serial)+1 FROM holds))",
    ] {
        assert_eq!(sql.execute(statement, [&name]).unwrap(), 1);
    }
    for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
    other.prune_all(&prune()).unwrap();
    assert_eq!(other.observation_of(&kept).unwrap().map(|row| row.outcome), Some(cjin_store::StoredOutcome::Result("pass".into())));
    assert_eq!(call.close_call(None), Ok(()));
    other.prune_all(&live("/work/a")).unwrap();
    assert_eq!(other.observation_of(&kept).unwrap().map(|row| row.outcome), Some(cjin_store::StoredOutcome::Result("pass".into())));
    other.prune_all(&prune()).unwrap();
    assert_eq!(other.observation_of(&kept).unwrap(), None);
}

fn damaged_call_case(statement: &str, check: impl FnOnce(&dyn Store, &dyn Store, &str, &str)) {
    let dir = tempfile::tempdir().unwrap();
    let earlier = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let other = open_store(dir.path(), "proof", "proof", Write).unwrap();
    earlier.start_call(&start(1, 1, "/work/a")).unwrap();
    let prior = earlier.save_run(&run("prior", "pass", &[]), &[]).unwrap();
    earlier.close_call(None).unwrap();
    call.start_call(&start(2, 2, "/work/a")).unwrap();
    let held = call.save_run(&run("held", "pass", &[]), &[]).unwrap();
    for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute(statement, []).unwrap(), 1);
    check(&call, &other, &prior, &held);
}

macro_rules! damaged_call_rows {
    ($(($case:ident, $sql:literal, $listed:literal)),+ $(,)?) => {$(
        mod $case {
            use super::*;

            #[test]
            fn unclosed_calls_lists_only_a_readable_call_row() {
                damaged_call_case($sql, |call, _, _, _| {
                    assert_eq!(call.unclosed_calls().map(|calls| calls.len()), Ok($listed));
                });
            }

            #[test]
            fn prune_removes_the_damaged_calls_result() {
                damaged_call_case($sql, |_, other, _, held| {
                    other.prune_all(&live("/work/a")).unwrap();
                    assert_eq!(other.observation_of(held).unwrap(), None);
                });
            }

            #[test]
            fn close_settles_nothing_and_keeps_prior_folder_holds() {
                damaged_call_case($sql, |call, other, prior, held| {
                    for key in ["new3", "new4"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
                    assert_eq!(call.close_call(None), Ok(()));
                    other.prune_all(&live("/work/a")).unwrap();
                    assert_eq!(other.observation_of(prior).unwrap().map(|row| row.outcome), Some(cjin_store::StoredOutcome::Result("pass".into())));
                    assert_eq!(other.observation_of(held).unwrap(), None);
                    other.prune_all(&prune()).unwrap();
                    assert_eq!(other.observation_of(prior).unwrap(), None);
                });
            }

            #[test]
            fn later_save_succeeds_but_does_not_restore_holds() {
                damaged_call_case($sql, |call, other, _, _| {
                    let saved = call.save_run(&run("later", "pass", &[]), &[]).unwrap();
                    assert_eq!(other.observation_of(&saved).unwrap().map(|row| row.outcome), Some(cjin_store::StoredOutcome::Result("pass".into())));
                    for key in ["new3", "new4"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
                    other.prune_all(&live("/work/a")).unwrap();
                    assert_eq!(other.observation_of(&saved).unwrap(), None);
                });
            }
        }
    )+};
}

damaged_call_rows!(
    (started_ms_blob, "UPDATE calls SET started_ms=X'ff'", 0),
    (pid_out_of_range, "UPDATE calls SET pid=4294967296", 0),
    (folder_blob, "UPDATE calls SET folder=X'ff'", 0),
    (written_time_blob, "UPDATE holds SET id=X'ff' WHERE holder='call' AND what='written'", 1),
);

fn receipt(code: &str) -> Receipt {
    Receipt::new("node".into(), "zut".into(), code.into(), Default::default(), Default::default(), vec![], vec![]).unwrap()
}

fn listing(store: &dyn Store, key: &str) {
    store.save_inventory_needing("source", key, &[Row::new(WT, "file", key)], &[], &[], None, &[]).unwrap();
}

fn has_listing(store: &dyn Store, key: &str) -> bool {
    store.inventories_of("source").unwrap().iter().any(|item| item.key == key)
}

#[test]
fn call_record_opens_only_for_a_changed_row_or_a_hold() {
    let mut failed = Vec::new();
    for (case, expected) in [
        ("no change", 0), ("add row", 1), ("change row", 1), ("remove row", 1), ("same program", 0),
        ("same build writes", 0), ("other build writes", 1), ("hold answer", 1), ("forget", 1),
    ] {
        for backend in ["memory", "database"] {
            let result = std::panic::catch_unwind(|| {
                let dir = tempfile::tempdir().unwrap();
                let memory = store_memory::Memory::default();
                let database = open_store(dir.path(), "proof", "proof", Write).unwrap();
                let store: &dyn Store = if backend == "memory" { &memory } else { &database };
                let id = if matches!(case, "hold answer" | "forget") {
                    store.save_run(&run("k", if case == "forget" { "error" } else { "pass" }, &[]), &[]).unwrap()
                } else {
                    String::new()
                };
                match case {
                    "change row" | "remove row" => store.save_pending("a", "waiting", &[]).unwrap(),
                    "same program" => store.learn_program("test", "program").unwrap(),
                    "same build writes" | "other build writes" => {
                        store.save_build_writes("unit", &["file-a".into(), "file-b".into()]).unwrap();
                    },
                    _ => (),
                }
                assert!(store.unclosed_calls().unwrap().is_empty(), "{case} {backend}: before start");
                let mut call = start(7, 70, "/work/first");
                if case == "forget" { call.kind = CallKind::Forget; }
                store.start_call(&call).unwrap();
                match case {
                    "no change" => store.clear_pending(&["never-pending"]).unwrap(),
                    "add row" => store.save_pending("a", "waiting", &[]).unwrap(),
                    "change row" => store.save_pending("a", "changed", &[]).unwrap(),
                    "remove row" => store.clear_pending(&["a"]).unwrap(),
                    "same program" => store.learn_program("test", "program").unwrap(),
                    "same build writes" => store.save_build_writes("unit", &["file-a".into(), "file-b".into()]).unwrap(),
                    "other build writes" => store.save_build_writes("unit", &["file-c".into()]).unwrap(),
                    "hold answer" => store.hold_answered(&[id], &[], &[]).unwrap(),
                    "forget" => { assert_eq!(store.forget_test("a", &["k".into()], None).unwrap(), 1); },
                    _ => unreachable!(),
                }
                assert_eq!(store.unclosed_calls().unwrap().len(), expected, "{case} {backend}");
            });
            if result.is_err() { failed.push(format!("{case}: {backend}")); }
        }
    }
    assert_eq!(failed, Vec::<String>::new(), "call recording cases failed");
}

#[test]
fn adopting_first_commit_does_not_open_a_call() {
    let store = store_memory::Memory::default();
    store.start_call(&start(7, 70, "/work/first")).unwrap();
    let adopted = store.open_as("aaaaaaaaaaaa", "aaaaaaaaaaaa1111111111111111111111111111").unwrap();
    assert_eq!(adopted.first_commit(), Ok(FirstCommit::Id("aaaaaaaaaaaa1111111111111111111111111111".into())));
    assert!(adopted.unclosed_calls().unwrap().is_empty());
}

#[test]
fn start_call_rejects_a_second_call_until_closed() {
    for (case, write_first, close_first, expected) in [
        ("tagged", false, false, Err("start_call: this handle already carries a call")),
        ("open", true, false, Err("start_call: this handle already carries a call")),
        ("closed", true, true, Ok(())),
    ] {
        both_handles_inspected(|open, _, _| {
            let store = open();
            store.start_call(&start(7, 70, "/work/first")).unwrap();
            if write_first {
                store.save_run(&run("first", "pass", &[]), &[]).unwrap();
            }
            if close_first {
                store.close_call(None).unwrap();
            }
            assert_eq!(store.start_call(&start(8, 80, "/work/second")), expected.map_err(str::to_string), "{case}");
            if !close_first {
                if !write_first {
                    store.save_run(&run("first", "pass", &[]), &[]).unwrap();
                }
                let calls = store.unclosed_calls().unwrap();
                assert_eq!(calls.len(), 1, "{case}");
                assert_eq!((calls[0].pid, calls[0].started_ms), (7, 70), "{case}");
            }
        });
    }
}

#[test]
fn call_record_fields_are_written_on_the_first_write() {
    for (kind, commit, expected_kind, expected_head) in [
        (CallKind::Prove, Some("abc"), "prove", Some("abc")),
        (CallKind::Prove, Some(""), "prove", None),
        (CallKind::Prove, None, "prove", None),
        (CallKind::Init, None, "init", None),
        (CallKind::Forget, None, "forget", None),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let mut call = start(7, 70, "/work/r");
        call.commit = commit.map(str::to_string);
        call.kind = kind;
        db.start_call(&call).unwrap();
        let count: i64 = sql.query_row("SELECT count(*) FROM calls", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 0, "{expected_kind}");
        let before = cjin_store::hold_times(SystemTime::now()).0;
        db.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let after = cjin_store::hold_times(SystemTime::now()).0;
        let (pid, started, folder, head, kind, written): (i64, i64, String, Option<String>, String, String) = sql
            .query_row("SELECT pid, started_ms, folder, head, kind, last_write FROM calls", [], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?))
            }).unwrap();
        assert_eq!((pid, started, folder.as_str(), head.as_deref(), kind.as_str()),
            (7, 70, "/work/r", expected_head, expected_kind));
        assert!(before <= written && written <= after, "{expected_kind}: {before} <= {written} <= {after}");
        let bytes = written.as_bytes();
        assert_eq!(bytes.len(), 20, "{written}");
        for (index, byte) in bytes.iter().enumerate() {
            match index {
                4 | 7 => assert_eq!(*byte, b'-', "{written}"),
                10 => assert_eq!(*byte, b'T', "{written}"),
                13 | 16 => assert_eq!(*byte, b':', "{written}"),
                19 => assert_eq!(*byte, b'Z', "{written}"),
                _ => assert!(byte.is_ascii_digit(), "{written}"),
            }
        }
        assert_eq!(sql.execute("UPDATE calls SET last_write=strftime('%Y-%m-%dT%H:%M:%SZ', last_write, ?1)", ["-3000 seconds"]).unwrap(), 1);
        let before = cjin_store::hold_times(SystemTime::now()).0;
        db.save_run(&run("later", "pass", &[]), &[]).unwrap();
        let after = cjin_store::hold_times(SystemTime::now()).0;
        let written: String = sql.query_row("SELECT last_write FROM calls", [], |row| row.get(0)).unwrap();
        assert!(before <= written && written <= after, "{expected_kind}: {before} <= {written} <= {after}");
    }
}

#[test]
fn each_write_refreshes_the_open_call_hold_time() {
    both_handles_timed(|open, pass_time| {
        let a = open();
        let b = open();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        let first = a.save_run(&run("hold-refresh-first", "pass", &[]), &[]).unwrap();
        pass_time(Duration::from_secs(50 * 60));
        a.save_run(&run("hold-refresh-second", "pass", &[]), &[]).unwrap();
        for key in ["hold-refresh-other-one", "hold-refresh-other-two"] { b.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        pass_time(Duration::from_secs(59 * 60));
        b.prune_all(&prune()).unwrap();
        assert!(b.observation_of(&first).unwrap().is_some());
        pass_time(Duration::from_secs(2 * 60));
        b.prune_all(&prune()).unwrap();
        assert!(b.observation_of(&first).unwrap().is_none());
    });
}

#[test]
fn refused_receipt_does_not_open_or_settle_a_call() {
    let dir = tempfile::tempdir().unwrap();
    let earlier = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let other = open_store(dir.path(), "proof", "proof", Write).unwrap();
    earlier.start_call(&start(1, 1, "/work/d")).unwrap();
    let held = earlier.save_run(&run("held", "pass", &[]), &[]).unwrap();
    earlier.close_call(Some(&holder("/work/d", vec![held.clone()], vec![]))).unwrap();
    let pass = other.save_run(&run("disputed", "pass", &[]), &[]).unwrap();
    other.save_run(&run("disputed", "fail", &[]), &[]).unwrap();
    for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
    let disputed = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
        vec![HeldTest { test: "a".into(), result: pass, outcome: "pass".into() }], vec![]).unwrap();
    let tagged = open_store(dir.path(), "proof", "proof", Write).unwrap();
    tagged.start_call(&start(2, 2, "/work/d")).unwrap();
    let error = tagged.save_receipt(&disputed).unwrap_err();
    assert!(error.starts_with(cjin_store::REFUSED_RECEIPT), "{error}");
    assert!(other.receipt_for("node", "zut", "code").unwrap().is_none());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let count: i64 = sql.query_row("SELECT count(*) FROM calls", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
    tagged.close_call(Some(&holder("/work/d", vec![], vec![]))).unwrap();
    other.prune_all(&live("/work/d")).unwrap();
    assert!(other.observation_of(&held).unwrap().is_some());
}

#[test]
fn hold_answered_writes_after_a_budget_only_latch() {
    let hour = Duration::from_secs(3600);
    both_latched_handles(hour, |tagged, other, deadline| {
        let old = other.save_run(&run("old", "pass", &[]), &[]).unwrap();
        for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        tagged.start_call(&start(1, 1, "/work/a")).unwrap();
        let now = Instant::now();
        deadline.spend(now, now + hour);
        assert!(Unusable::of(&tagged.rows_of("a", "old").unwrap_err()).is_some());
        assert!(tagged.read_budget_passed());
        assert_eq!(tagged.hold_answered(&[old.clone()], &[], &[]), Ok(()));
        other.prune_all(&prune()).unwrap();
        assert!(other.observation_of(&old).unwrap().is_some());
    });
}

#[test]
fn hold_answered_refuses_an_unusable_latch() {
    both_latched_handles(Duration::ZERO, |tagged, other, _| {
        let old = other.save_run(&run("old", "pass", &[]), &[]).unwrap();
        for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        tagged.start_call(&start(1, 1, "/work/a")).unwrap();
        tagged.save_run(&run("latch", "pass", &[]), &[]).unwrap();
        let error = tagged.rows_of("a", "old").unwrap_err();
        assert!(Unusable::of(&error).is_some());
        assert!(!tagged.read_budget_passed());
        assert_eq!(tagged.hold_answered(&[old.clone()], &[], &[]).unwrap_err(), error);
        other.prune_all(&prune()).unwrap();
        assert!(other.observation_of(&old).unwrap().is_none());
    });
}

#[test]
fn a_close_on_a_handle_that_never_wrote_leaves_holds_unchanged() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        a.start_call(&start(1, 1, "/work/one")).unwrap();
        let held = a.save_run(&run("held", "pass", &[]), &[]).unwrap();
        a.close_call(Some(&holder("/work/one", vec![held.clone()], vec![]))).unwrap();
        let other_handle = open();
        let other = other_handle.save_run(&run("other", "pass", &[]), &[]).unwrap();
        let b = open();
        b.start_call(&start(2, 2, "/work/one")).unwrap();
        b.close_call(Some(&holder("/work/one", vec![other.clone()], vec![]))).unwrap();
        for key in ["new1", "new2"] { other_handle.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        other_handle.prune_all(&live("/work/one")).unwrap();
        assert_eq!(other_handle.observation_of(&held).unwrap().map(|row| row.outcome), Some(cjin_store::StoredOutcome::Result("pass".into())));
        assert_eq!(other_handle.observation_of(&other).unwrap(), None);
    });
}

#[test]
fn a_trimmed_calls_close_records_its_holds() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let other = open();
        a.start_call(&start(1, 1, "/work/one")).unwrap();
        let held = a.save_run(&run("held", "pass", &[]), &[]).unwrap();
        let mut newer = Vec::new();
        for pid in 2..=u32::try_from(cjin_store::KEPT_CALLS + 1).unwrap() {
            let handle = open();
            handle.start_call(&start(pid, i64::from(pid), "/work/other")).unwrap();
            handle.hold_answered(&["held".into()], &[], &[]).unwrap();
            newer.push(handle);
        }
        assert!(other.unclosed_calls().unwrap().iter().all(|call| call.pid != 1));
        a.close_call(Some(&holder("/work/one", vec![held.clone()], vec![]))).unwrap();
        for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        other.prune_all(&live("/work/one")).unwrap();
        assert_eq!(other.observation_of(&held).unwrap().map(|row| row.outcome), Some(cjin_store::StoredOutcome::Result("pass".into())));
    });
}

#[test]
fn open_call_saves_survive_another_calls_prune() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let b = open();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        let ids: Vec<_> = ["k1", "k2", "k3", "k4"].iter().map(|key| a.save_run(&run(key, "pass", &[]), &[]).unwrap()).collect();
        let receipt_id = a.save_receipt(&receipt("c1")).unwrap();
        listing(&*a, "l1");
        let control = b.save_run(&run("control", "pass", &[]), &[]).unwrap();
        let control_receipt = b.save_receipt(&receipt("control")).unwrap();
        listing(&*b, "control");
        for key in ["new1", "new2"] { b.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        for key in ["l2", "l3"] { listing(&*b, key); }
        let newer: Vec<_> = ["c2", "c3"].iter().map(|code| b.save_receipt(&receipt(code)).unwrap()).collect();
        b.start_call(&start(2, 2, "/work/b")).unwrap();
        b.hold_answered(&["held".into()], &[], &[]).unwrap();
        b.prune_all(&prune()).unwrap();
        for id in ids { assert!(b.observation_of(&id).unwrap().is_some()); }
        assert!(b.receipt(&receipt_id).unwrap().is_some());
        assert!(has_listing(&*b, "l1"));
        assert!(b.observation_of(&control).unwrap().is_none());
        assert!(b.receipt(&control_receipt).unwrap().is_none());
        assert!(!has_listing(&*b, "control"));
        for id in &newer { assert!(b.receipt(id).unwrap().is_some()); }
    });
}

#[test]
fn replacing_save_keeps_another_calls_held_result_until_close() {
    support::both_handles_inspected(|open, _, sql| {
        let a = open();
        let b = open();
        let result = b.save_run(&run("k", "pass", &[]), &[]).unwrap();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        a.hold_answered(&[result.clone()], &[], &[]).unwrap();
        let replacement = b.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[], &[]).unwrap();
        let observations = b.observations_of(&["a".into()]).unwrap();
        let ids: Vec<_> = support::read(observations.get(&("a".into(), "k".into())).unwrap()).iter().map(|item| &item.id).collect();
        assert_eq!(ids, vec![&replacement[0]]);
        assert_eq!(b.output_for(&result), Ok(None));
        assert_eq!(b.observation_of(&result), Ok(None));
        support::assert_observation_rows(sql, &result, 1);
        assert_eq!(b.prune_all(&prune()).unwrap().results, 0);
        assert_eq!(b.output_for(&replacement[0]).unwrap().as_deref(), Some("log"));
        support::assert_observation_rows(sql, &result, 1);
        a.close_call(None).unwrap();
        assert_eq!(b.prune_all(&prune()).unwrap().results, 1);
        assert_eq!(b.output_for(&replacement[0]).unwrap().as_deref(), Some("log"));
        support::assert_observation_rows(sql, &result, 0);
    });
}

#[test]
fn deferred_receipt_answers_nothing_to_either_call() {
    for (case, with_older) in [("no older receipt", false), ("older receipt", true)] {
        both_handles_inspected(|open, _, _| {
            let a = open();
            let b = open();
            let older = Receipt::new("node".into(), "zut".into(), "old-code".into(),
                [("old.rs".into(), "old-hash".into())].into(), [("/old".into(), "old-outside".into())].into(),
                vec![], vec![]).unwrap();
            if with_older {
                b.save_receipt(&older).unwrap();
            }
            let result = b.save_run(&run("k", "pass", &[]), &[]).unwrap();
            let doomed = Receipt::new("node".into(), "zut".into(), "code".into(),
                [("new.rs".into(), "new-hash".into())].into(), [("/new".into(), "new-outside".into())].into(),
                vec![HeldTest { test: "a".into(), result, outcome: "pass".into() }], vec![]).unwrap();
            let env = [("TOOL".into(), cjin_store::CallerEnvValue::Digest("env-digest".into()))].into();
            let id = b.save_receipt_with_config(&doomed, &env, "config-digest").unwrap();
            a.start_call(&start(1, 1, "/work/a")).unwrap();
            a.hold_answered(&[], &[id.clone()], &[]).unwrap();
            for store in [&*a, &*b] {
                assert_eq!(store.caller_env_of_receipt(&id).unwrap(), Some(env.clone()), "{case}");
                assert_eq!(store.config_digest_of_receipt(&id).unwrap(), Some("config-digest".into()), "{case}");
                assert_eq!(store.receipt(&id).unwrap(), Some(doomed.clone()), "{case}");
                assert_eq!(store.latest_receipt("node", "zut").unwrap(), Some(doomed.clone()), "{case}");
            }
            b.start_call(&start(2, 2, "/work/b")).unwrap();
            b.hold_answered(&[], &[], &[]).unwrap();
            b.save_run(&run("k", "fail", &[]), &[]).unwrap();
            let expected = if with_older { Some(older.clone()) } else { None };
            let states = if with_older {
                Some(cjin_store::States { files: [("old.rs".into(), "old-hash".into())].into(),
                    outside: [("/old".into(), "old-outside".into())].into() })
            } else {
                None
            };
            let parent = Receipt::new("parent".into(), "zit".into(), "parent-code".into(),
                Default::default(), Default::default(), vec![], vec![(id.clone(), "pass".into())]).unwrap();
            for (caller, store) in [("holding", &*a), ("other", &*b)] {
                assert_eq!(store.receipt(&id).unwrap(), None, "{case}: {caller}");
                assert_eq!(store.caller_env_of_receipt(&id).unwrap(), None, "{case}: {caller}");
                assert_eq!(store.config_digest_of_receipt(&id).unwrap(), None, "{case}: {caller}");
                assert_eq!(store.receipt_for("node", "zut", "code").unwrap(), None, "{case}: {caller}");
                assert_eq!(store.latest_receipt("node", "zut").unwrap(), expected, "{case}: {caller}");
                assert_eq!(store.latest_states("node", "zut").unwrap(), states, "{case}: {caller}");
                let error = store.save_receipt(&parent).unwrap_err();
                assert!(error.starts_with(cjin_store::REFUSED_RECEIPT), "{case}: {caller}: {error}");
            }
            for code in ["newer1", "newer2"] { b.save_receipt(&receipt(code)).unwrap(); }
            assert_eq!(b.prune_all(&prune()).unwrap().receipts, if with_older { 1 } else { 0 }, "{case}: held");
            for store in [&*a, &*b] {
                assert_eq!(store.receipt(&id).unwrap(), None, "{case}: after prune");
                assert_eq!(store.config_digest_of_receipt(&id).unwrap(), None, "{case}: after prune");
            }
            a.close_call(None).unwrap();
            assert_eq!(b.prune_all(&prune()).unwrap().receipts, 1, "{case}: released");
        });
    }
}

#[test]
fn deferred_receipt_row_goes_when_the_hold_ends() {
    for (case, close) in [("close", true), ("age out", false)] {
        both_handles_inspected(|open, age, _| {
            let a = open();
            let b = open();
            let result = b.save_run(&run("k", "pass", &[]), &[]).unwrap();
            let doomed = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
                vec![HeldTest { test: "a".into(), result, outcome: "pass".into() }], vec![]).unwrap();
            let id = b.save_receipt(&doomed).unwrap();
            for code in ["newer1", "newer2"] { b.save_receipt(&receipt(code)).unwrap(); }
            let mut call = start(1, 1, "/work/a");
            call.kind = CallKind::Init;
            a.start_call(&call).unwrap();
            a.hold_answered(&[], &[id], &[]).unwrap();
            b.save_run(&run("k", "fail", &[]), &[]).unwrap();
            assert_eq!(b.prune_all(&prune()).unwrap().receipts, 0, "{case}: held");
            if close { a.close_call(None).unwrap(); } else { age(); }
            assert_eq!(b.prune_all(&prune()).unwrap().receipts, 1, "{case}: released");
        });
    }
}

#[test]
fn deferred_root_holds_no_results_or_children() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let b = open();
        let standing = b.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let old = b.save_run(&cjin_store::SavedRun { test: "t2", ..run("old", "pass", &[]) }, &[]).unwrap();
        let child = b.save_receipt(&receipt("child")).unwrap();
        for code in ["new-child-1", "new-child-2"] { b.save_receipt(&receipt(code)).unwrap(); }
        let root = Receipt::new("root".into(), "zit".into(), "code".into(), Default::default(), Default::default(),
            vec![
                HeldTest { test: "a".into(), result: standing, outcome: "pass".into() },
                HeldTest { test: "t2".into(), result: old.clone(), outcome: "pass".into() },
            ], vec![(child.clone(), "pass".into())]).unwrap();
        let root_id = b.save_receipt(&root).unwrap();
        for key in ["new1", "new2"] {
            b.save_run(&cjin_store::SavedRun { test: "t2", ..run(key, "pass", &[]) }, &[]).unwrap();
        }
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        a.hold_answered(&[], &[root_id.clone()], &[]).unwrap();
        b.save_run(&run("k", "fail", &[]), &[]).unwrap();
        assert!(b.receipt(&root_id).unwrap().is_none());
        assert!(b.receipt(&child).unwrap().is_some());
        assert!(b.observation_of(&old).unwrap().is_some());
        b.prune_all(&prune()).unwrap();
        assert!(b.observation_of(&old).unwrap().is_none());
        assert!(b.receipt(&child).unwrap().is_none());
    });
}

#[test]
fn a_failure_after_the_hold_ends_starts_no_chain_from_a_deferred_receipt() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let b = open();
        let result = b.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let doomed = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
            vec![HeldTest { test: "a".into(), result, outcome: "pass".into() }], vec![]).unwrap();
        let id = b.save_receipt(&doomed).unwrap();
        for code in ["newer1", "newer2"] { b.save_receipt(&receipt(code)).unwrap(); }
        let mut call = start(1, 1, "/work/a");
        call.kind = CallKind::Init;
        a.start_call(&call).unwrap();
        a.hold_answered(&[], &[id], &[]).unwrap();
        b.save_run(&run("k", "fail", &[]), &[]).unwrap();
        a.close_call(None).unwrap();
        b.save_run(&run("k", "fail", &[]), &[]).unwrap();
        assert_eq!(b.prune_all(&prune()).unwrap().receipts, 1);
    });
}

#[test]
fn a_deferred_parent_is_no_link_in_a_later_chain() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let b = open();
        let parent_result = b.save_run(&run("parent", "pass", &[]), &[]).unwrap();
        let child_result = b.save_run(&cjin_store::SavedRun { test: "child-test", ..run("child", "pass", &[]) }, &[]).unwrap();
        let child = Receipt::new("child".into(), "zut".into(), "child-code".into(), Default::default(), Default::default(),
            vec![HeldTest { test: "child-test".into(), result: child_result, outcome: "pass".into() }], vec![]).unwrap();
        let child_id = b.save_receipt(&child).unwrap();
        let parent = Receipt::new("parent".into(), "zit".into(), "parent-code".into(), Default::default(), Default::default(),
            vec![HeldTest { test: "a".into(), result: parent_result, outcome: "pass".into() }],
            vec![(child_id.clone(), "pass".into())]).unwrap();
        let parent_id = b.save_receipt(&parent).unwrap();
        for code in ["newer1", "newer2"] {
            let newer = Receipt::new("parent".into(), "zit".into(), code.into(), Default::default(), Default::default(),
                vec![], vec![]).unwrap();
            b.save_receipt(&newer).unwrap();
        }
        let mut call = start(1, 1, "/work/a");
        call.kind = CallKind::Init;
        a.start_call(&call).unwrap();
        a.hold_answered(&[], &[parent_id.clone()], &[]).unwrap();
        b.start_call(&start(2, 2, "/work/b")).unwrap();
        b.hold_answered(&[], &[], &[]).unwrap();
        b.save_run(&run("parent", "fail", &[]), &[]).unwrap();
        assert!(b.receipt(&parent_id).unwrap().is_none());
        assert_eq!(b.receipt(&child_id).unwrap(), Some(child));
        a.close_call(None).unwrap();
        b.save_run(&cjin_store::SavedRun { test: "child-test", ..run("child", "fail", &[]) }, &[]).unwrap();
        assert!(b.receipt(&child_id).unwrap().is_none());
        assert_eq!(b.prune_all(&prune()).unwrap().receipts, 1);
    });
}

#[test]
fn replacing_save_releases_another_calls_held_result_after_age_out() {
    support::both_handles_inspected(|open, age, sql| {
        let a = open();
        let b = open();
        let result = b.save_run(&run("k", "pass", &[]), &[]).unwrap();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        a.hold_answered(&[result.clone()], &[], &[]).unwrap();
        let replacement = b.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[], &[]).unwrap();
        assert_eq!(b.output_for(&result), Ok(None));
        assert_eq!(b.observation_of(&result), Ok(None));
        support::assert_observation_rows(sql, &result, 1);
        assert_eq!(b.prune_all(&prune()).unwrap().results, 0);
        assert_eq!(b.output_for(&replacement[0]).unwrap().as_deref(), Some("log"));
        support::assert_observation_rows(sql, &result, 1);
        age();
        assert_eq!(b.prune_all(&prune()).unwrap().results, 1);
        assert_eq!(b.output_for(&replacement[0]).unwrap().as_deref(), Some("log"));
        support::assert_observation_rows(sql, &result, 0);
    });
}

#[test]
fn failing_save_does_not_defer_for_an_aged_out_call() {
    both_handles_inspected(|open, age, _| {
        let a = open();
        let b = open();
        let result = b.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
            vec![HeldTest { test: "a".into(), result, outcome: "pass".into() }], vec![]).unwrap();
        let id = b.save_receipt(&receipt).unwrap();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        a.hold_answered(&[], &[id.clone()], &[]).unwrap();
        age();
        b.save_run(&run("k", "fail", &[]), &[]).unwrap();
        assert!(b.receipt(&id).unwrap().is_none());
    });
}

#[test]
fn own_replacing_save_keeps_its_held_result_until_close() {
    support::both_handles_inspected(|open, _, sql| {
        let a = open();
        let b = open();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        let result = a.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let replacement = a.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[], &[]).unwrap();
        assert_eq!(b.output_for(&result), Ok(None));
        assert_eq!(b.observation_of(&result), Ok(None));
        support::assert_observation_rows(sql, &result, 1);
        assert_eq!(b.prune_all(&prune()).unwrap().results, 0);
        assert_eq!(b.output_for(&replacement[0]).unwrap().as_deref(), Some("log"));
        support::assert_observation_rows(sql, &result, 1);
        a.close_call(None).unwrap();
        assert_eq!(b.prune_all(&prune()).unwrap().results, 1);
        assert_eq!(b.output_for(&replacement[0]).unwrap().as_deref(), Some("log"));
        support::assert_observation_rows(sql, &result, 0);
    });
}

#[test]
fn failing_save_removes_the_same_calls_held_receipt() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        let result = a.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
            vec![HeldTest { test: "a".into(), result, outcome: "pass".into() }], vec![]).unwrap();
        let id = a.save_receipt(&receipt).unwrap();
        a.save_run(&run("k", "fail", &[]), &[]).unwrap();
        assert!(a.receipt(&id).unwrap().is_none());
    });
}

#[test]
fn closing_releases_open_call_saves() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let b = open();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        let ids: Vec<_> = ["k1", "k2", "k3", "k4"].iter().map(|key| a.save_run(&run(key, "pass", &[]), &[]).unwrap()).collect();
        let receipt_id = a.save_receipt(&receipt("c1")).unwrap();
        listing(&*a, "l1");
        for code in ["c2", "c3"] { b.save_receipt(&receipt(code)).unwrap(); }
        for key in ["l2", "l3"] { listing(&*b, key); }
        a.close_call(None).unwrap();
        b.prune_all(&prune()).unwrap();
        assert!(b.observation_of(&ids[0]).unwrap().is_none());
        for id in &ids[2..] { assert!(b.observation_of(id).unwrap().is_some()); }
        assert!(b.receipt(&receipt_id).unwrap().is_none());
        assert!(!has_listing(&*b, "l1"));
    });
}

#[test]
fn stale_open_call_saves_are_released() {
    both_handles_inspected(|open, age, _| {
        let a = open();
        let b = open();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        let ids: Vec<_> = ["k1", "k2", "k3"].iter().map(|key| a.save_run(&run(key, "pass", &[]), &[]).unwrap()).collect();
        age();
        b.prune_all(&prune()).unwrap();
        assert!(b.observation_of(&ids[0]).unwrap().is_none());
        for id in &ids[1..] { assert!(b.observation_of(id).unwrap().is_some()); }
    });
}

#[test]
fn aged_out_call_cannot_hold_later_saves_or_settle() {
    both_handles_inspected(|open, age, _| {
        let a = open();
        let b = open();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        a.save_run(&run("first", "pass", &[]), &[]).unwrap();
        age();
        b.prune_all(&prune()).unwrap();
        let later = a.save_run(&run("later", "pass", &[]), &[]).unwrap();
        for key in ["new1", "new2"] { b.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        b.prune_all(&prune()).unwrap();
        assert!(b.observation_of(&later).unwrap().is_none());
        let settled = a.save_run(&run("settled", "pass", &[]), &[]).unwrap();
        for key in ["new3", "new4"] { b.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        a.close_call(Some(&holder("/work/a", vec![settled.clone()], vec![]))).unwrap();
        b.prune_all(&live("/work/a")).unwrap();
        assert!(b.observation_of(&settled).unwrap().is_none());
    });
}

#[test]
fn answered_items_are_held_only_by_tagged_calls() {
    for tagged in [false, true] {
        both_handles_inspected(|open, _, _| {
            let a = open();
            let b = open();
            let result = b.save_run(&run("old", "pass", &[]), &[]).unwrap();
            let receipt_id = b.save_receipt(&receipt("c1")).unwrap();
            listing(&*b, "l1");
            for key in ["new1", "new2"] { b.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
            for code in ["c2", "c3"] { b.save_receipt(&receipt(code)).unwrap(); }
            for key in ["l2", "l3"] { listing(&*b, key); }
            if tagged { a.start_call(&start(1, 1, "/work/a")).unwrap(); }
            a.hold_answered(&[result.clone()], &[receipt_id.clone()], &[("source".into(), "l1".into())]).unwrap();
            b.prune_all(&prune()).unwrap();
            assert_eq!(b.observation_of(&result).unwrap().is_some(), tagged);
            assert_eq!(b.receipt(&receipt_id).unwrap().is_some(), tagged);
            assert_eq!(has_listing(&*b, "l1"), tagged);
        });
    }
}

#[test]
fn prove_close_settles_its_own_holds() {
    for (case, folders, commits) in [
        ("live folder", vec!["/work/p".into()], vec![]),
        ("live commit", vec![], vec!["c1".into()]),
    ] {
        both_handles_inspected(|open, _, _| {
            let a = open();
            let b = open();
            let mut call = start(1, 1, "/work/p");
            call.commit = Some("c1".into());
            a.start_call(&call).unwrap();
            let ids: Vec<_> = ["old1", "old2", "old3"].iter()
                .map(|key| a.save_run(&run(key, "pass", &[]), &[]).unwrap()).collect();
            listing(&*a, "old-listing");
            a.close_call(None).unwrap();
            let control = b.save_run(&run("control", "pass", &[]), &[]).unwrap();
            listing(&*b, "control-listing");
            for key in ["new1", "new2"] { b.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
            for key in ["new-listing1", "new-listing2"] { listing(&*b, key); }
            b.start_call(&start(2, 2, "/work/b")).unwrap();
            b.hold_answered(&["held".into()], &[], &[]).unwrap();
            b.prune_all(&Prune { live: Some(Live { folders: folders.clone(), commits: commits.clone() }), ..prune() }).unwrap();
            for id in ids { assert!(b.observation_of(&id).unwrap().is_some(), "{case}: {id}"); }
            assert!(has_listing(&*b, "old-listing"), "{case}");
            assert!(b.observation_of(&control).unwrap().is_none(), "{case}");
            assert!(!has_listing(&*b, "control-listing"), "{case}");
        });
    }
}

#[test]
fn prove_close_without_commit_is_held_only_by_its_folder() {
    for (commit_case, commit) in [("empty", Some("")), ("absent", None)] {
        for (live_case, folders, commits, keep_a) in [
            ("live folder", vec!["/work/x".into()], vec![], true),
            ("empty live commit", vec![], vec!["".into()], false),
        ] {
            both_handles_inspected(|open, _, _| {
                let a = open();
                let b = open();
                let other = open();
                let mut call_a = start(1, 1, "/work/x");
                call_a.commit = commit.map(str::to_string);
                let mut call_b = start(2, 2, "/work/y");
                call_b.commit = commit.map(str::to_string);
                a.start_call(&call_a).unwrap();
                b.start_call(&call_b).unwrap();
                let old_a = a.save_run(&run("old-a", "pass", &[]), &[]).unwrap();
                let old_b = b.save_run(&run("old-b", "pass", &[]), &[]).unwrap();
                a.close_call(None).unwrap();
                b.close_call(None).unwrap();
                for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
                other.prune_all(&Prune {
                    live: Some(Live { folders: folders.clone(), commits: commits.clone() }), ..prune()
                }).unwrap();
                assert_eq!(other.observation_of(&old_a).unwrap().is_some(), keep_a, "{commit_case}, {live_case}: a");
                assert!(other.observation_of(&old_b).unwrap().is_none(), "{commit_case}, {live_case}: b");
            });
        }
    }
}

#[test]
fn prove_close_with_none_respects_start_order() {
    both_handles_inspected(|open, _, _| {
        let earlier = open();
        let later = open();
        let other = open();
        earlier.start_call(&start(1, 1, "/work/q")).unwrap();
        later.start_call(&start(2, 2, "/work/q")).unwrap();
        let old = earlier.save_run(&run("earlier", "pass", &[]), &[]).unwrap();
        let kept = later.save_run(&run("later", "pass", &[]), &[]).unwrap();
        later.close_call(None).unwrap();
        earlier.close_call(None).unwrap();
        for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        other.prune_all(&live("/work/q")).unwrap();
        assert!(other.observation_of(&kept).unwrap().is_some());
        assert!(other.observation_of(&old).unwrap().is_none());
    });
}

#[test]
fn init_and_forget_close_settle_nothing() {
    for kind in [CallKind::Init, CallKind::Forget] {
        both_handles_inspected(|open, _, _| {
            let a = open();
            let b = open();
            let mut call = start(1, 1, "/work/p");
            call.kind = kind;
            a.start_call(&call).unwrap();
            let ids: Vec<_> = ["old1", "old2", "old3"].iter()
                .map(|key| a.save_run(&run(key, "pass", &[]), &[]).unwrap()).collect();
            listing(&*a, "old-listing");
            a.close_call(None).unwrap();
            for key in ["new1", "new2"] { b.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
            for key in ["new-listing1", "new-listing2"] { listing(&*b, key); }
            b.start_call(&start(2, 2, "/work/b")).unwrap();
            b.hold_answered(&["held".into()], &[], &[]).unwrap();
            b.prune_all(&live("/work/p")).unwrap();
            for id in ids { assert!(b.observation_of(&id).unwrap().is_none(), "{kind:?}: {id}"); }
            assert!(!has_listing(&*b, "old-listing"), "{kind:?}");
        });
    }
}

#[test]
fn later_start_wins_even_when_it_closes_first() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let b = open();
        let other = open();
        a.start_call(&start(1, 1, "/work/f")).unwrap();
        b.start_call(&start(2, 2, "/work/f")).unwrap();
        let ra = a.save_run(&run("a", "pass", &[]), &[]).unwrap();
        let rb = b.save_run(&run("b", "pass", &[]), &[]).unwrap();
        for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        b.close_call(Some(&holder("/work/f", vec![rb.clone()], vec![]))).unwrap();
        a.close_call(Some(&holder("/work/f", vec![ra.clone()], vec![]))).unwrap();
        other.prune_all(&live("/work/f")).unwrap();
        assert!(other.observation_of(&rb).unwrap().is_some());
        assert!(other.observation_of(&ra).unwrap().is_none());
    });
}

#[test]
fn trimmed_open_call_still_holds_its_result() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let other = open();
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        let old = a.save_run(&run("old", "pass", &[]), &[]).unwrap();
        let mut newer = Vec::new();
        for pid in 2..=21 {
            let handle = open();
            handle.start_call(&start(pid, i64::from(pid), "/work/other")).unwrap();
            handle.hold_answered(&["held".into()], &[], &[]).unwrap();
            newer.push(handle);
        }
        assert!(other.unclosed_calls().unwrap().iter().all(|call| call.pid != 1));
        for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        other.prune_all(&prune()).unwrap();
        assert!(other.observation_of(&old).unwrap().is_some());
        a.close_call(None).unwrap();
        other.prune_all(&prune()).unwrap();
        assert!(other.observation_of(&old).unwrap().is_none());
    });
}

#[test]
fn settling_same_folder_does_not_remove_an_open_calls_holds() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let b = open();
        let other = open();
        a.start_call(&start(1, 1, "/work/f")).unwrap();
        let old = a.save_run(&run("old", "pass", &[]), &[]).unwrap();
        b.start_call(&start(2, 2, "/work/f")).unwrap();
        b.hold_answered(&["held".into()], &[], &[]).unwrap();
        b.close_call(Some(&holder("/work/f", vec![], vec![]))).unwrap();
        for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
        other.prune_all(&live("/work/f")).unwrap();
        assert!(other.observation_of(&old).unwrap().is_some());
        a.close_call(None).unwrap();
        other.prune_all(&live("/work/f")).unwrap();
        assert!(other.observation_of(&old).unwrap().is_none());
    });
}

#[test]
fn closed_holder_keeps_its_old_listing() {
    both_handles_inspected(|open, _, _| {
        let a = open();
        let b = open();
        for key in ["held", "unheld", "new1", "new2"] { listing(&*b, key); }
        a.start_call(&start(1, 1, "/work/a")).unwrap();
        a.hold_answered(&["held".into()], &[], &[]).unwrap();
        a.close_call(Some(&holder("/work/a", vec![], vec![("source".into(), "held".into())]))).unwrap();
        b.prune_all(&live("/work/a")).unwrap();
        assert!(has_listing(&*b, "held"));
        assert!(!has_listing(&*b, "unheld"));
    });
}
