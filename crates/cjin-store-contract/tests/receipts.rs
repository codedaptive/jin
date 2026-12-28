// codechi:test zit
mod support;
use ccsrv_db::OpenMode::Write;
use cjin_receipt::{HeldTest, Receipt};
use cjin_store::{BuildReads, History, Newest, Observations, Receipts, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{both, read, run};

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
        db.forget_test("a", &["k".into()], None).unwrap();
        let ids = db.save_runs(&[run("k", "pass", &[])]).unwrap();
        db.save_receipt(&receipt("zone:z", "zut", "a", &ids[0], "h", &[])).unwrap();
    });
}

#[test]
fn an_unreadable_error_takes_no_part_in_a_dispute() {
    let mut failed = Vec::new();
    for (case, damage, after_pass, asks_receipt_for) in [
        ("unreadable output", "UPDATE outputs SET text=X'00ff' WHERE id=?1", false, true),
        ("unreadable forgotten flag", "UPDATE observations SET forgotten='x' WHERE id=?1", true, false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let error = db.save_run(&run("k", "error", &[])).unwrap();
            let apply = || {
                let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
                assert_eq!(sql.execute(damage, [&error]).unwrap(), 1, "{case}");
            };
            if !after_pass { apply(); }
            let pass = db.save_run(&run("k", "pass", &[])).unwrap();
            if after_pass { apply(); }
            let receipt = proof(&pass, "h");
            let id = db.save_receipt(&receipt).unwrap();
            assert_eq!(db.receipt(&id).unwrap(), Some(receipt.clone()), "{case}");
            if asks_receipt_for {
                assert_eq!(db.receipt_for("repo", "zut", "h").unwrap(), Some(receipt), "{case}");
            }
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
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
        assert_eq!(db.receipt(&id).unwrap().as_ref(), Some(&first));
        assert_eq!(db.receipt(&next).unwrap().as_ref(), Some(&newest));
        assert_eq!(db.receipt_for("repo", "zut", "hash").unwrap().as_ref(), Some(&first));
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
fn a_resaved_receipt_is_the_newest_for_its_node_level_and_code() {
    both(|db| {
        let first = proof("one", "hash");
        let second = proof("two", "hash");
        let other = proof("three", "other");
        db.save_receipt(&first).unwrap();
        db.save_receipt(&second).unwrap();
        db.save_receipt(&other).unwrap();
        assert_eq!(db.latest_receipt("repo", "zut").unwrap().as_ref(), Some(&other));
        assert_eq!(db.receipt_for("repo", "zut", "hash").unwrap().as_ref(), Some(&second));
        for _ in 0..2 {
            assert_eq!(db.save_receipt(&first).unwrap(), first.id());
            assert_eq!(db.latest_receipt("repo", "zut").unwrap().as_ref(), Some(&first));
            assert_eq!(db.receipt_for("repo", "zut", "hash").unwrap().as_ref(), Some(&first));
        }
    });
}

#[test]
fn a_resaved_newest_receipt_writes_nothing_and_an_older_one_takes_the_next_sequences() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let (first, second) = (proof("one", "hash"), proof("two", "hash"));
    db.save_receipt(&first).unwrap();
    db.save_receipt(&second).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let sequences = |id: String| -> (i64, i64) {
        sql.query_row("SELECT s.sequence, r.sequence FROM receipt_states s JOIN receipts r ON r.id = s.id WHERE s.id = ?1",
            [&id], |row| Ok((row.get(0)?, row.get(1)?))).unwrap()
    };
    assert_eq!([sequences(first.id()), sequences(second.id())], [(1, 1), (2, 2)]);
    for (step, resaved, expected) in [
        ("newest second", &second, [(1, 1), (2, 2)]),
        ("older first", &first, [(3, 3), (2, 2)]),
        ("newest first", &first, [(3, 3), (2, 2)]),
    ] {
        db.save_receipt(resaved).unwrap();
        assert_eq!([sequences(first.id()), sequences(second.id())], expected, "{step}");
    }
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
        assert_eq!(read(&observed[&("a".into(), "key".into())])[0].outcome, "pass");
        assert_eq!(read(&observed[&("b".into(), "other".into())])[0].outcome, "fail");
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
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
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
fn unsettled_among_names_each_test_of_the_prefixes_holding_a_result_not_forgotten_that_is_not_a_pass() {
    both(|db| {
        db.save_runs(&[
            run("k", "pass", &[]), SavedRun { test: "b", ..run("k", "fail", &[]) }, SavedRun { test: "c", ..run("k", "error", &[]) },
            SavedRun { test: "d", ..run("k", "fail", &[]) },
        ]).unwrap();
        db.save_runs_replacing(&[SavedRun { test: "d", ..run("k", "pass", &[]) }], "cargo", "crates/a", &[],
            &[("d".into(), vec!["k".into()])], &[]).unwrap();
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
