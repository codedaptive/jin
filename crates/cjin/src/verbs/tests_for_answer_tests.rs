// codechi:test zut
use super::ask::Ask;
use super::tests_for_answer::tests_for_answer as subject;
use crate::store_call::{CallKind, StoreCall};
use cjin_rows::Row;
use cjin_store::{Deadline, Observation, Observations, Paths, SavedRun, StoredObservation};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::{Duration, Instant};

type Key = (String, String);

struct StandIn {
    entries: BTreeMap<String, BTreeSet<Key>>,
    reads: Cell<usize>,
    asked: RefCell<Vec<String>>,
    fail_at: Option<usize>,
    observations: HashMap<Key, Vec<Observation>>,
    outputs: HashMap<String, String>,
    damaged: BTreeSet<String>,
    changed: BTreeSet<String>,
}

impl Paths for StandIn {
    fn groups_of(&self, _: &[Key]) -> Result<HashMap<Key, Vec<Row>>, String> { unreachable!() }
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<Key>, String> {
        let read = self.reads.get() + 1;
        self.reads.set(read);
        if self.fail_at == Some(read) {
            return Err(Deadline::new(Duration::ZERO).check("tests_for_paths", Instant::now()).unwrap_err().to_string());
        }
        if hash.is_some() && self.changed.contains(name) { return Ok(BTreeSet::new()); }
        Ok(self.entries.get(name).cloned().unwrap_or_default())
    }
    fn readers(&self, _: &str, _: &str) -> Result<BTreeSet<Key>, String> { unreachable!() }
}

impl Observations for StandIn {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<Key, Vec<Observation>>, String> {
        self.asked.borrow_mut().extend_from_slice(tests);
        Ok(self.observations.iter().filter(|((test, _), _)| tests.contains(test)).map(|(k, v)| (k.clone(), v.clone())).collect())
    }
    fn unsettled_among(&self, _: &[String]) -> Result<BTreeSet<String>, String> { unreachable!() }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        if self.damaged.contains(id) { return Err("damaged".into()); }
        Ok(self.outputs.get(id).cloned())
    }
    fn observation_of(&self, _: &str) -> Result<Option<StoredObservation>, String> { unreachable!() }
    fn save_runs(&self, _: &[SavedRun]) -> Result<Vec<String>, String> { unreachable!() }
    fn forget_test(&self, _: &str, _: &[String]) -> Result<usize, String> { unreachable!() }
}

fn tests_for_answer(case: &str) {
    let deadline = matches!(case, "deadline_json" | "deadline_text");
    let tests: &[&str] = match case {
        "precedence_unreadable" => &["placed", "unplaced"],
        "precedence_unplaced" => &["unplaced", "no_level", "above"],
        "precedence_no_level" => &["no_level", "above"],
        "precedence_level" => &["above"],
        "no_level" => &["no_level"],
        _ => &["placed"],
    };
    let mut entries: BTreeMap<String, BTreeSet<Key>> = [("a".into(), tests.iter().map(|t| (t.to_string(), "key".into())).collect())].into();
    if case == "precedence_unreadable" { entries.insert("b".into(), [("old".into(), "key".into())].into()); }
    if matches!(case, "readable_and_unreadable_tests_in_one_file" | "unplaced_unreadable_test_counted_once") {
        entries.insert("a".into(), [("t1".into(), "key".into()), ("t2".into(), "key".into())].into());
    }
    if case == "tests_not_known_names_unreadable_and_unplaced" {
        entries.insert("a".into(), [("t1".into(), "key".into()), ("t2".into(), "key".into()), ("unplaced".into(), "key".into())].into());
    }
    if case == "two_unreadable_tests_in_one_file" {
        entries.insert("a".into(), [("t1".into(), "key".into()), ("t2".into(), "key".into()), ("t3".into(), "key".into())].into());
    }
    if case == "one_read_per_test_name" {
        entries.insert("a".into(), [("t1".into(), "k1".into())].into());
        entries.insert("b".into(), [("t1".into(), "k2".into())].into());
    }
    if case == "one_test_unreadable_in_two_listed_files" {
        entries.insert("a".into(), [("ta".into(), "key".into()), ("t2".into(), "key".into())].into());
        entries.insert("b".into(), [("tb".into(), "key".into()), ("t2".into(), "key".into())].into());
    }
    if case == "readable_in_one_listed_file_unreadable_in_another" {
        entries.insert("a".into(), [("ta".into(), "key".into()), ("t1".into(), "k1".into())].into());
        entries.insert("b".into(), [("t1".into(), "k2".into())].into());
    }
    let history: &[(&str, &str)] = match case {
        "pass_then_skipped" | "pass_then_skipped_text" => &[("p1", "pass"), ("s1", "skipped")],
        "pass_then_error_with_skip_text" | "pass_then_real_error" => &[("p1", "pass"), ("e1", "error")],
        "only_skip" => &[("s1", "skipped")],
        "unreadable" | "precedence_unreadable" => &[("bad", "error")],
        "readable_newer" => &[("bad", "error"), ("p2", "pass")],
        "newer_unreadable_over_readable" => &[("p1", "pass"), ("bad", "error")],
        "readable_and_unreadable_tests_in_one_file" | "two_unreadable_tests_in_one_file" | "unplaced_unreadable_test_counted_once" | "one_read_per_test_name" | "tests_not_known_names_unreadable_and_unplaced" => &[("p1", "pass")],
        _ => &[("r1", "pass")],
    };
    let mut observations: HashMap<Key, Vec<Observation>> = [(("placed".into(), "key".into()), history.iter().map(|(id, outcome)|
        Observation { id: (*id).into(), outcome: (*outcome).into(), cjin: None }).collect())].into();
    if matches!(case, "readable_and_unreadable_tests_in_one_file" | "two_unreadable_tests_in_one_file" | "unplaced_unreadable_test_counted_once" | "one_read_per_test_name" | "tests_not_known_names_unreadable_and_unplaced") {
        let pass = observations[&("placed".into(), "key".into())][0].clone();
        if case != "one_read_per_test_name" {
            let mut bad = pass.clone();
            bad.id = "bad".into();
            bad.outcome = "error".into();
            observations.insert(("t1".into(), "key".into()), vec![pass]);
            if case == "two_unreadable_tests_in_one_file" {
                let mut bad2 = bad.clone();
                bad2.id = "bad2".into();
                observations.insert(("t3".into(), "key".into()), vec![bad2]);
            }
            observations.insert(("t2".into(), "key".into()), vec![bad]);
        } else {
            observations.insert(("t1".into(), "k1".into()), vec![pass.clone()]);
            observations.insert(("t1".into(), "k2".into()), vec![pass]);
        }
    }
    if case == "one_test_unreadable_in_two_listed_files" {
        let pass = Observation { id: "p1".into(), outcome: "pass".into(), cjin: None };
        let bad = Observation { id: "bad".into(), outcome: "error".into(), cjin: None };
        observations.insert(("ta".into(), "key".into()), vec![pass.clone()]);
        observations.insert(("tb".into(), "key".into()), vec![pass]);
        observations.insert(("t2".into(), "key".into()), vec![bad]);
    }
    if case == "readable_in_one_listed_file_unreadable_in_another" {
        let pass = Observation { id: "p1".into(), outcome: "pass".into(), cjin: None };
        let bad = Observation { id: "bad".into(), outcome: "error".into(), cjin: None };
        observations.insert(("ta".into(), "key".into()), vec![pass.clone()]);
        observations.insert(("t1".into(), "k1".into()), vec![bad]);
        observations.insert(("t1".into(), "k2".into()), vec![pass]);
    }
    let outputs = [("e1".into(), if case == "pass_then_error_with_skip_text" {
        "the test was skipped when run".into()
    } else { "a real failure".into() })].into();
    let damaged = if matches!(case, "unreadable" | "precedence_unreadable" | "readable_newer" | "newer_unreadable_over_readable" | "readable_and_unreadable_tests_in_one_file" | "unplaced_unreadable_test_counted_once" | "one_test_unreadable_in_two_listed_files" | "readable_in_one_listed_file_unreadable_in_another" | "tests_not_known_names_unreadable_and_unplaced") {
        ["bad".into()].into()
    } else if case == "two_unreadable_tests_in_one_file" {
        ["bad".into(), "bad2".into()].into()
    } else { BTreeSet::new() };
    let changed = if case == "precedence_unreadable" { ["b".into()].into() } else { BTreeSet::new() };
    let store = StandIn { entries, reads: Cell::new(0), asked: RefCell::new(Vec::new()), fail_at: deadline.then_some(2), observations, outputs, damaged, changed };
    let rows: Vec<_> = if deadline { vec![("a", "ha"), ("b", "hb"), ("c", "hc")] } else if matches!(case, "precedence_unreadable" | "one_read_per_test_name" | "one_test_unreadable_in_two_listed_files" | "readable_in_one_listed_file_unreadable_in_another") { vec![("a", "ha"), ("b", "hb")] } else { vec![("a", "ha")] }
        .into_iter().map(|(f, h)| (f.into(), h.into())).collect();
    let call = StoreCall::saying(CallKind::TestsFor, |_| {}).with_deadline(Duration::ZERO);
    let placements: BTreeMap<_, _> = [("placed", Some(("p.rs", false))), ("unplaced", None),
        ("no_level", Some(("n.rs", false))), ("above", Some(("x.rs", false))),
        ("t1", Some(("t1.rs", false))), ("t2", if case == "unplaced_unreadable_test_counted_once" { None } else { Some(("t2.rs", false)) }),
        ("t3", Some(("t3.rs", false))), ("ta", Some(("ta.rs", false))), ("tb", Some(("tb.rs", false)))].into();
    let levels: BTreeMap<String, Vec<String>> = [("placed".into(), vec!["zut".into()]),
        ("no_level".into(), vec![]), ("above".into(), vec!["zit".into()]),
        ("t1".into(), vec!["zut".into()]), ("t2".into(), vec!["zut".into()]), ("t3".into(), vec!["zut".into()]),
        ("ta".into(), vec!["zut".into()]), ("tb".into(), vec!["zut".into()])].into();
    let has_level = case.starts_with("precedence_");
    let ask = Ask { json: !matches!(case, "deadline_text" | "pass_then_skipped_text"), level: has_level.then_some("zut"),
        keep: &|levels: &[String]| !has_level || levels.iter().any(|l| l == "zut") };
    let (text, lines) = subject(&store, &store, &rows, &call, &|| deadline,
        &mut |test| Ok(placements.get(test).copied().flatten().map(|(p, b)| (p.into(), b))),
        &mut |known| Ok(known.keys().map(|test| (test.clone(), levels[test].clone())).collect()), &ask).unwrap();
    let late = "2 files left out because they were not checked in time; the same command checks them again";
    let (expected, stderr) = match case {
        "deadline_json" | "deadline_text" => (json!({"version":1,"tests":[{"test":"placed","file":"a","level":"zut","levels":["zut"],"result_id":"r1","outcome":"pass","time":0}],"not_known":[{"path":"b","reason":"not-checked"},{"path":"c","reason":"not-checked"}],"tests_not_known":[]}), vec![late]),
        "no_level" | "precedence_no_level" => (json!({"version":1,"tests":[],"not_known":[{"path":"a","reason":"no-level"}],"tests_not_known":[]}), vec!["a: its tests have no level to run at (rule 3.5)"]),
        "precedence_unplaced" => (json!({"version":1,"tests":[],"not_known":[{"path":"a","reason":"unplaced"}],"tests_not_known":[{"test":"unplaced","reason":"unplaced"}]}), vec!["1 test left out: its file is not known until a prove stores it.", "a: its tests are not placed yet; prove lists them"]),
        "precedence_level" => (json!({"version":1,"tests":[],"not_known":[{"path":"a","reason":"level"}],"tests_not_known":[]}), vec!["a: tested only above zut"]),
        "no_level_argument" => (json!({"version":1,"tests":[{"test":"placed","file":"a","level":"zut","levels":["zut"],"result_id":"r1","outcome":"pass","time":0}],"not_known":[],"tests_not_known":[]}), vec![]),
        "pass_then_skipped" | "pass_then_skipped_text" => (json!({"version":1,"tests":[{"test":"placed","file":"a","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0}],"not_known":[],"tests_not_known":[]}), vec![]),
        "pass_then_error_with_skip_text" | "pass_then_real_error" => (json!({"version":1,"tests":[{"test":"placed","file":"a","level":"zut","levels":["zut"],"result_id":"e1","outcome":"error","time":0}],"not_known":[],"tests_not_known":[]}), vec![]),
        "readable_and_unreadable_tests_in_one_file" | "unplaced_unreadable_test_counted_once" => (json!({"version":1,"tests":[{"test":"t1","file":"a","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0}],"not_known":[],"tests_not_known":[{"test":"t2","reason":"unreadable"}]}), vec!["1 test left out: its stored results cannot be read."]),
        "two_unreadable_tests_in_one_file" => (json!({"version":1,"tests":[{"test":"t1","file":"a","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0}],"not_known":[],"tests_not_known":[{"test":"t2","reason":"unreadable"},{"test":"t3","reason":"unreadable"}]}), vec!["2 tests left out: their stored results cannot be read."]),
        "one_read_per_test_name" => (json!({"version":1,"tests":[{"test":"t1","file":"a","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0},{"test":"t1","file":"b","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0}],"not_known":[],"tests_not_known":[]}), vec![]),
        "one_test_unreadable_in_two_listed_files" => (json!({"version":1,"tests":[{"test":"ta","file":"a","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0},{"test":"tb","file":"b","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0}],"not_known":[],"tests_not_known":[{"test":"t2","reason":"unreadable"}]}), vec!["1 test left out: its stored results cannot be read."]),
        "readable_in_one_listed_file_unreadable_in_another" => (json!({"version":1,"tests":[{"test":"ta","file":"a","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0},{"test":"t1","file":"b","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0}],"not_known":[],"tests_not_known":[]}), vec![]),
        "unreadable" | "newer_unreadable_over_readable" => (json!({"version":1,"tests":[],"not_known":[{"path":"a","reason":"unreadable"}],"tests_not_known":[]}), vec!["a: its stored results cannot be read"]),
        "precedence_unreadable" => (json!({"version":1,"tests":[],"not_known":[{"path":"a","reason":"unreadable"},{"path":"b","reason":"changed"}],"tests_not_known":[{"test":"unplaced","reason":"unplaced"}]}), vec!["1 test left out: its file is not known until a prove stores it.", "a: its stored results cannot be read", "b: changed since its stored results; prove runs them again"]),
        "readable_newer" => (json!({"version":1,"tests":[{"test":"placed","file":"a","level":"zut","levels":["zut"],"result_id":"p2","outcome":"pass","time":0}],"not_known":[],"tests_not_known":[]}), vec![]),
        "tests_not_known_names_unreadable_and_unplaced" => (json!({"version":1,"tests":[{"test":"t1","file":"a","level":"zut","levels":["zut"],"result_id":"p1","outcome":"pass","time":0}],"not_known":[],"tests_not_known":[{"test":"t2","reason":"unreadable"},{"test":"unplaced","reason":"unplaced"}]}), vec!["1 test left out: its file is not known until a prove stores it.", "1 test left out: its stored results cannot be read."]),
        "only_skip" => (json!({"version":1,"tests":[{"test":"placed","file":"a","level":"zut","levels":["zut"],"result_id":"","outcome":"none","time":0}],"not_known":[],"tests_not_known":[]}), vec![]),
        _ => unreachable!(),
    };
    if matches!(case, "deadline_text" | "pass_then_skipped_text") { assert_eq!(text, "a pass placed\n", "{case}"); }
    else { assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), expected, "{case}"); }
    assert_eq!(lines, stderr, "{case}");
    if case == "one_read_per_test_name" {
        assert_eq!(store.asked.borrow().iter().filter(|name| name.as_str() == "t1").count(), 1, "{case}");
    }
}

macro_rules! cases {
    ($($name:ident: $case:literal),+ $(,)?) => {$ (
        #[test]
        fn $name() { tests_for_answer($case); }
    )+};
}

cases! {
    deadline_json: "deadline_json",
    deadline_text: "deadline_text",
    no_level: "no_level",
    unplaced_precedes_other_causes: "precedence_unplaced",
    no_level_precedes_level: "precedence_no_level",
    level_only: "precedence_level",
    no_level_argument_keeps_placed_test: "no_level_argument",
    pass_then_skipped: "pass_then_skipped",
    pass_then_skipped_text: "pass_then_skipped_text",
    pass_then_error_with_skip_text: "pass_then_error_with_skip_text",
    pass_then_real_error: "pass_then_real_error",
    only_skip: "only_skip",
    unreadable_only: "unreadable",
    readable_newer_than_unreadable: "readable_newer",
    unreadable_precedes_unplaced_and_changed_stays_changed: "precedence_unreadable",
    newer_unreadable_over_readable: "newer_unreadable_over_readable",
    readable_and_unreadable_tests_in_one_file: "readable_and_unreadable_tests_in_one_file",
    two_unreadable_tests_in_one_file: "two_unreadable_tests_in_one_file",
    unplaced_unreadable_test_counted_once: "unplaced_unreadable_test_counted_once",
    one_read_per_test_name: "one_read_per_test_name",
    one_test_unreadable_in_two_listed_files: "one_test_unreadable_in_two_listed_files",
    readable_in_one_listed_file_unreadable_in_another: "readable_in_one_listed_file_unreadable_in_another",
    tests_not_known_names_unreadable_and_unplaced: "tests_not_known_names_unreadable_and_unplaced",
}
