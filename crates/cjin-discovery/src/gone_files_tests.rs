// codechi:test zut
use super::gone_files;
use cjin_rows::{Row, ABSENT, LIST, UNCHECKED, WT};
use cjin_store::{Observations, SavedRun, StoredInventory};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use store_memory::Memory;

type Runs<'a> = &'a [(&'a str, &'a [&'a str])];
type Case<'a> = (&'a str, Vec<Vec<Row>>, Runs<'a>, &'a dyn Fn(&str, usize) -> String, String, usize);

const TAIL: &str = ", which no longer exists. Delete the test or point it at the new file.";

fn answer(lists: Vec<Vec<Row>>, runs: Runs, now: &dyn Fn(&str, usize) -> String) -> (String, usize) {
    let db = Memory::default();
    for (i, (test, files)) in runs.iter().enumerate() {
        let rows: Vec<Row> = files.iter().map(|f| Row::new(WT, *f, "1")).collect();
        let key = format!("k{i}");
        let run = SavedRun { test, key: &key, rows: &rows, duration_ms: 1, platform: "p", outcome: "pass", output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    let tests: Vec<String> = runs.iter().map(|(test, _)| test.to_string()).collect();
    let stored: Vec<StoredInventory> = lists.into_iter().enumerate()
        .map(|(i, rows)| StoredInventory { key: format!("k{i}"), rows, tests: tests.clone(), ignored: Vec::new(), needs_features: None }).collect();
    let seen = RefCell::new(BTreeMap::<String, usize>::new());
    let calls = Cell::new(0);
    let current = |row: &Row| {
        calls.set(calls.get() + 1);
        let mut seen = seen.borrow_mut();
        let n = seen.entry(row.name.clone()).or_default();
        *n += 1;
        now(&row.name, *n)
    };
    let out = gone_files(&current, &db, &stored, "build failed".into());
    (out, calls.get())
}

#[test]
fn gone_files_checks_each_deleted_name_once() {
    let wt = |name: &str, hash: &str| Row::new(WT, name, hash);
    let small = vec![
        vec![wt("p/a.py", "1"), wt("p/b.py", "1"), wt("p/kept.py", "1"), wt("p/never.py", ABSENT), wt("p/u.py", "1"), Row::new(LIST, "p", "x")],
        vec![wt("p/a.py", "2"), wt("p/b.py", "1")],
        vec![wt("p/b.py", "1"), wt("p/c.py", "1"), wt("p/u.py", "2")],
    ];
    let small_now = |name: &str, n: usize| match (name, n) {
        ("p/kept.py", _) => "1".to_string(),
        ("p/u.py", 1) => UNCHECKED.to_string(),
        _ => ABSENT.to_string(),
    };
    let small_runs: Runs = &[("r:t1", &["p/a.py", "p/b.py"]), ("r:t2", &["p/b.py"]), ("r:t3", &["p/kept.py"]), ("r:t4", &["p/u.py"]), ("r:t1", &["p/a.py"])];
    let small_expected = format!(
        "1:r:t1 tests p/a.py{TAIL}\nr:t2 tests p/b.py{TAIL}\nr:t4 tests p/u.py{TAIL}\nbuild failed"
    );
    let size: Vec<Vec<Row>> = (0..50).map(|list| (0..2000).map(|f| wt(&format!("f/{f:04}.py"), &format!("{list}"))).collect()).collect();
    let size_runs: Runs = &[("r:s0", &["f/0000.py"]), ("r:s1", &["f/1000.py"])];
    let size_expected = format!("1:r:s0 tests f/0000.py{TAIL}\nr:s1 tests f/1000.py{TAIL}\nbuild failed");
    let all_gone = |_: &str, _: usize| ABSENT.to_string();
    let rows: [Case; 2] = [
        ("three lists naming a, b and u again; u unchecked at first; r:t1 read a and b at k0, only a at its newest k4", small, small_runs, &small_now, small_expected, 6),
        ("2000 deleted files in each of 50 lists", size, size_runs, &all_gone, size_expected, 2000),
    ];
    for (name, lists, runs, now, expected, lookups) in rows {
        let (out, calls) = answer(lists, runs, now);
        assert_eq!(out, expected, "{name}");
        assert_eq!(calls, lookups, "{name}: lookups made");
    }
}

#[test]
fn a_reader_through_a_dependency_build_is_not_named() {
    let db = Memory::default();
    let gone = "glk/src/body.rs";
    let earlier = "rs:glk/unit/glk::lib_tests::earlier";
    let newest = "rs:glk/unit/glk::lib_tests::newest";
    let aria = "rs:aria/bin/aria::refusal::frozen_tests::r_is_one";
    let saves: [(&str, &str, &[&str]); 4] = [
        (earlier, "k1", &[gone, "glk/src/lib.rs"]),
        (earlier, "k2", &["glk/src/lib.rs"]),
        (newest, "k3", &[gone, "glk/src/lib.rs"]),
        (aria, "k4", &["aria/src/main.rs", gone, "glk/src/lib.rs"]),
    ];
    for (test, key, files) in saves {
        let rows: Vec<Row> = files.iter().map(|f| Row::new(WT, *f, "1")).collect();
        db.save_run(&SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome: "pass", output: "", caller: "test", group: None }).unwrap();
    }
    let readers = cjin_store::Paths::tests_for_paths(&db, gone, None).unwrap();
    assert_eq!(readers.len(), 3, "the store records three readers of {gone}: {readers:?}");
    let glk = [StoredInventory {
        key: "listing".into(), rows: vec![Row::new(WT, gone, "1"), Row::new(WT, "glk/src/lib.rs", "1")],
        tests: vec![earlier.into(), newest.into()], ignored: Vec::new(), needs_features: None,
    }];
    let now = |row: &Row| if row.name == gone { ABSENT.to_string() } else { row.hash.clone() };
    let out = gone_files(&now, &db, &glk, "build failed".into());
    let cases = [
        ("a test of another root that read the file only through its dependency build", aria, false),
        ("a test of the failed root that read the file only at an earlier key", earlier, false),
        ("a test of the failed root whose newest key read the file", newest, true),
    ];
    for (name, test, named) in cases {
        assert_eq!(out.contains(&format!("{test} tests {gone}{TAIL}")), named, "{name}: {out}");
    }
    assert_eq!(out.matches(TAIL).count(), 1, "only the failed root's newest readers are named: {out}");
}

#[test]
fn a_store_that_cannot_answer_the_look_leaves_the_calls_store_unusable() {
    let expired = Memory::default().with_deadline(cjin_store::Deadline::new(std::time::Duration::ZERO));
    let call = crate::MissingStore::new(&expired);
    let look = crate::MissingStore::new(&call);
    let stored = [StoredInventory { key: "k".into(), rows: vec![Row::new(WT, "p/a.py", "1")], tests: Vec::new(), ignored: Vec::new(), needs_features: None }];
    let out = gone_files(&|_| ABSENT.to_string(), &look, &stored, "build failed".into());
    assert_eq!(out, "build failed");
    assert!(call.unusable());
    let said = call.said().unwrap();
    assert!(said.starts_with("store unusable for this call"), "{said}");
    assert!(said.ends_with("; the gone-files look was cut short: the tests that read the gone files it named could not all be named."), "{said}");

    let elsewhere = Memory::default().with_deadline(cjin_store::Deadline::new(std::time::Duration::ZERO));
    let outside = crate::MissingStore::new(&elsewhere);
    assert!(cjin_store::Inventories::inventories_of(&outside, "r:p").unwrap().is_empty());
    let said = outside.said().unwrap();
    assert!(said.starts_with("store unusable for this call") && !said.contains("could not all be named"), "{said}");
}
