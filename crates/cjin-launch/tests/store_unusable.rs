// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_runner::{told_to_stop, RunError, TestRun};
use cjin_store::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::Duration;
use store_memory::Memory;

struct FailingStore {
    memory: Memory,
    failure: &'static str,
    failure_text: String,
    calls: AtomicUsize,
    failed: AtomicBool,
    writes_after_failure: AtomicUsize,
    spared: AtomicUsize,
}

impl FailingStore {
    fn new(failure: &'static str, failure_text: String) -> Self {
        Self {
            memory: Memory::default(), failure, failure_text, calls: AtomicUsize::new(0),
            failed: AtomicBool::new(false), writes_after_failure: AtomicUsize::new(0), spared: AtomicUsize::new(0),
        }
    }

    fn sparing(self, calls: usize) -> Self {
        self.spared.store(calls, SeqCst);
        self
    }

    fn check(&self, method: &str, writes: bool) -> Result<(), String> {
        if writes && self.failed.load(SeqCst) {
            self.writes_after_failure.fetch_add(1, SeqCst);
        }
        if method == self.failure && self.spared.fetch_update(SeqCst, SeqCst, |n| n.checked_sub(1)).is_ok() {
            return Ok(());
        }
        if method == self.failure {
            self.calls.fetch_add(1, SeqCst);
            self.failed.store(true, SeqCst);
            return Err(self.failure_text.clone());
        }
        Ok(())
    }
}

impl Store for FailingStore {}

impl Receipts for FailingStore {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        self.check("save_receipt", true)?; self.memory.save_receipt(receipt)
    }
    fn save_receipt_with_caller_env(&self, receipt: &Receipt, env: &CallerEnv) -> Result<String, String> {
        self.check("save_receipt_with_caller_env", true)?; self.memory.save_receipt_with_caller_env(receipt, env)
    }
    fn caller_env_of_receipt(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        self.check("caller_env_of_receipt", false)?; self.memory.caller_env_of_receipt(id)
    }
    fn save_receipt_with_config(&self, receipt: &Receipt, env: &CallerEnv, config_digest: &str) -> Result<String, String> {
        self.check("save_receipt_with_config", true)?; self.memory.save_receipt_with_config(receipt, env, config_digest)
    }
    fn config_digest_of_receipt(&self, id: &str) -> Result<Option<String>, String> {
        self.check("config_digest_of_receipt", false)?; self.memory.config_digest_of_receipt(id)
    }
    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.check("receipt", false)?; self.memory.receipt(id)
    }
    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        self.check("receipt_for", false)?; self.memory.receipt_for(node, level, code)
    }
    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        self.check("latest_receipt", false)?; self.memory.latest_receipt(node, level)
    }
}

impl BuildReads for FailingStore {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        self.check("programs", false)?; self.memory.programs(test)
    }
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.check("learn_program", true)?; self.memory.learn_program(test, program)
    }
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        self.check("build_reads", false)?; self.memory.build_reads(unit, artifact)
    }
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.check("save_build_reads", true)?; self.memory.save_build_reads(unit, artifact, rows)
    }
}

impl Observations for FailingStore {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        self.check("observations_of", false)?; self.memory.observations_of(tests)
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.check("unsettled_among", false)?; self.memory.unsettled_among(prefixes)
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.check("output_for", false)?; self.memory.output_for(id)
    }
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.check("save_runs", true)?; self.memory.save_runs(runs)
    }
    fn save_runs_replacing(&self, runs: &[SavedRun], replaced: &[(String, Vec<String>)], kept: &[String]) -> Result<Vec<String>, String> {
        self.check("save_runs_replacing", true)?; self.memory.save_runs_replacing(runs, replaced, kept)
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.check("forget_test", true)?; self.memory.forget_test(test, keys)
    }
    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        self.check("forget_passes", true)?; self.memory.forget_passes(tests)
    }
}

impl RegistrationIndex for FailingStore {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        self.check("registrations_of", false)?; self.memory.registrations_of(tests)
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.check("rows_of", false)?; self.memory.rows_of(test, key)
    }
}

impl Paths for FailingStore {
    fn groups_of(&self, wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String> {
        self.check("groups_of", false)?; self.memory.groups_of(wanted)
    }
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        self.check("tests_for_paths", false)?; self.memory.tests_for_paths(name, hash)
    }
    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String> {
        self.check("readers", false)?; self.memory.readers(kind, name)
    }
}

impl Inventories for FailingStore {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.check("inventories_of", false)?; self.memory.inventories_of(source)
    }
    fn save_inventory(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String]) -> Result<(), String> {
        self.check("save_inventory", true)?; self.memory.save_inventory(source, key, rows, tests, ignored)
    }
}

impl History for FailingStore {
    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String> {
        self.check("pending_of", false)?; self.memory.pending_of(tests)
    }
    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String> {
        self.check("save_pending", true)?; self.memory.save_pending(test, reason, inputs)
    }
    fn clear_pending(&self, tests: &[&str]) -> Result<(), String> {
        self.check("clear_pending", true)?; self.memory.clear_pending(tests)
    }
    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String> {
        self.check("update_faults", true)?; self.memory.update_faults(completed, faults)
    }
    fn save_findings(&self, findings: &[Finding]) -> Result<(), String> {
        self.check("save_findings", true)?; self.memory.save_findings(findings)
    }
    fn save_invocation(&self, call: &Invocation) -> Result<(), String> {
        self.check("save_invocation", true)?; self.memory.save_invocation(call)
    }
    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        self.check("findings", false)?; self.memory.findings()
    }
}

fn passed() -> TestRun {
    TestRun {
        reason: None,
        input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
        untracked: Vec::new(),
    }
}

fn exercise(store: &(dyn Store + Sync), mode: &str) -> (Result<(), String>, Report) {
    let cases: Vec<_> = ["a", "b"].into_iter().map(|name| {
        let node = format!("tests/test_{name}.py::test_{name}");
        (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let mut report = Report::default();
    let first_attempt = AtomicBool::new(true);
    let result = Launch::default().run(store, "test", &cases, &mut report, 1, |_| true, |unit| {
        if unit[0].id == "py:tests/test_a.py::test_a" {
            let learned = mode == "learn_always" || (mode == "learn_program" && first_attempt.swap(false, SeqCst));
            if learned {
                return Err(RunError::Learned(vec!["app/bin/tool".into()]));
            }
            if mode == "save_pending" {
                return Err(RunError::Pending {
                    retry_on_change: Some(vec![Row::new(WT, "file", "after")]),
                    message: "edited".into(), tree_changed: true, tracer_fault: false, fault: None, reads: Vec::new(),
                });
            }
        }
        Ok(unit.iter().map(|case| {
            let mut run = passed();
            if mode == "save_findings" && case.id == "py:tests/test_a.py::test_a" {
                run.leftovers = vec!["out.txt".into()];
            }
            run
        }).collect())
    });
    (result, report)
}

#[test]
fn run_keeps_results_when_the_store_becomes_unusable() {
    let mut failed = Vec::new();
    let plain = "store unavailable";
    let tagged = Unusable::new("save_runs: the store's reads passed their 60 s budget").to_string();
    let (a, b) = ("py:tests/test_a.py::test_a", "py:tests/test_b.py::test_b");
    for (label, mode, method, text, findings, ran, pending) in [
        ("save_runs fails", "save_runs", "save_runs", plain,
            vec!["store unusable for this call: save_runs: store unavailable"], &[a, b][..], &[][..]),
        ("save_findings fails", "save_findings", "save_findings", plain,
            vec!["py:tests/test_a.py::test_a left behind out.txt. Remove test outputs before returning.",
                "store unusable for this call: save_findings: store unavailable"], &[a, b], &[]),
        ("learn_program fails", "learn_program", "learn_program", plain,
            vec!["store unusable for this call: learn_program: store unavailable"], &[a, b], &[]),
        ("learn_program fails and every run starts a new program", "learn_always", "learn_program", plain,
            vec!["store unusable for this call: learn_program: store unavailable"], &[b], &[a]),
        ("save_pending fails", "save_pending", "save_pending", plain,
            vec!["edited", "store unusable for this call: save_pending: store unavailable"], &[b], &[a]),
        ("tagged save_runs fails", "save_runs", "save_runs", tagged.as_str(),
            vec!["store unusable for this call: save_runs: the store's reads passed their 60 s budget"], &[a, b], &[]),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let store = FailingStore::new(method, text.into());
            let (result, report) = exercise(&store, mode);
            assert!(result.is_ok(), "{label}: run returned {result:?}");
            let ran_ids: Vec<_> = report.ran.iter().map(|item| item.case.id.as_str()).collect();
            let pending_ids: Vec<_> = report.pending.iter().map(|item| item.0.id.as_str()).collect();
            assert_eq!(ran_ids, ran, "{label}: ran");
            assert_eq!(pending_ids, pending, "{label}: pending");
            assert_eq!(report.findings, findings, "{label}: findings");
            if mode == "learn_always" {
                assert_eq!(report.refusal, None, "{label}: refusal");
            }
            assert_eq!(store.calls.load(SeqCst), 1, "{label}: {method} calls");
            assert_eq!(store.writes_after_failure.load(SeqCst), 0, "{label}: writes after failure");
        });
        if outcome.is_err() {
            failed.push(label);
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn replacing_launch_saves_over_the_older_result_on_its_key() {
    let mut failed = Vec::new();
    for (label, failure, steps, expected_k2) in [
        ("replacing removes the older result on its key and keeps other keys", "",
            &[(false, false, ["fail", "fail"]), (true, false, ["pass", "pass"])][..],
            [&["pass"][..], &["pass"]]),
        ("a failed replacing save keeps the old", "save_runs_replacing",
            &[(false, false, ["fail", "fail"]), (true, false, ["pass", "pass"])],
            [&["fail"][..], &["fail"]]),
        ("a non-replacing launch saves as today", "",
            &[(false, false, ["fail", "fail"]), (false, false, ["pass", "pass"])],
            [&["fail", "pass"][..], &["fail", "pass"]]),
        ("a replacing skip goes to store, which keeps the failure on its key; the pass beside it still replaces", "",
            &[(false, false, ["fail", "fail"]), (true, false, ["skipped", "pass"])],
            [&["fail", "skipped"][..], &["pass"]]),
        ("a skip under --full drops the pre-call pass and keeps a failure", "",
            &[(false, false, ["fail", "fail"]), (false, false, ["pass", "pass"]),
                (true, false, ["skipped", "skipped"])],
            [&["fail", "skipped"][..], &["fail", "skipped"]]),
        ("a test at two levels in one full call keeps both results", "",
            &[(false, false, ["fail", "fail"]), (true, false, ["pass", "pass"]),
                (true, true, ["pass", "pass"])],
            [&["pass", "pass"][..], &["pass", "pass"]]),
        ("one full call launching a test twice on one key keeps its pass and its fail", "",
            &[(false, false, ["fail", "fail"]), (true, false, ["pass", "pass"]),
                (true, true, ["fail", "fail"])],
            [&["pass", "fail"][..], &["pass", "fail"]]),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let store = FailingStore::new(failure, "store unavailable".into());
            let cases = vec![
                (TestCase { id: "py:tests/test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "tests/test_a.py::test_a".into() } }, vec![]),
                (TestCase { id: "cargo:kit/test/check::case".into(), runner: "cargo".into(),
                    kind: TestKind::Cargo { root: "kit".into(), kind: "test".into(),
                        target: "check".into(), name: "case".into() } }, vec![]),
            ];
            let ids: Vec<_> = cases.iter().map(|(case, _)| case.id.clone()).collect();
            let launch = |replacing, saved, hash, results: [&str; 2], older: &HashMap<(String, String), Vec<Observation>>| {
                let mut report = Report::default();
                let mut holding = BTreeMap::<String, Vec<String>>::new();
                for (test, key) in store.observations_of(&ids).unwrap().into_keys() {
                    if !older.contains_key(&(test.clone(), key.clone())) {
                        holding.entry(test).or_default().push(key);
                    }
                }
                Launch { replacing, saved, holding, ..Launch::default() }.run(&store, "test", &cases, &mut report, 1, |_| true, |unit| {
                    Ok(unit.iter().map(|case| {
                        let mut run = passed();
                        run.rows = vec![Row::new(WT, "src.rs", hash)];
                        run.outcome = results[usize::from(case.id == ids[1])].into();
                        run
                    }).collect())
                }).unwrap();
                report
            };
            launch(false, Vec::new(), "h1", ["fail", "fail"], &HashMap::new());
            let first = store.observations_of(&ids).unwrap();
            let mut saved = Vec::new();
            for &(replacing, carry, results) in steps {
                let report = launch(replacing, if carry { saved } else { Vec::new() }, "h2", results, &first);
                if !failure.is_empty() && replacing {
                    assert!(report.findings.contains(&"store unusable for this call: save_runs_replacing: store unavailable".into()),
                        "{label}: findings: {:?}", report.findings);
                    assert_eq!(store.calls.load(SeqCst), 1, "{label}: save calls");
                }
                saved = report.ran.iter().filter(|item| !item.result_id.is_empty())
                    .map(|item| item.result_id.clone()).collect();
            }
            let after = store.observations_of(&ids).unwrap();
            for (id, expected) in ids.iter().zip(expected_k2) {
                let k1: Vec<_> = first.keys().filter(|(test, _)| test == id).collect();
                let k2: Vec<_> = after.keys().filter(|key| key.0 == *id && !first.contains_key(*key)).collect();
                assert_eq!(k1.len(), 1, "{label}: first key for {id}");
                assert_eq!(k2.len(), 1, "{label}: second key for {id}");
                let outcomes = |key| after.get(key).unwrap().iter().map(|obs| obs.outcome.as_str()).collect::<Vec<_>>();
                assert_eq!(outcomes(k1[0]), vec!["fail"], "{label}: first key for {id}");
                assert_eq!(outcomes(k2[0]), expected, "{label}: second key for {id}");
            }
        });
        if outcome.is_err() {
            failed.push(label);
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn full_run_forgets_each_units_passes_just_before_it_launches() {
    let (a, b) = ("py:tests/test_a.py::test_a", "py:tests/test_b.py::test_b");
    let stopped = told_to_stop(a);
    let mut failed = Vec::new();
    let unusable_save = "store unusable for this call: save_runs_replacing: store unavailable";
    for (label, failure, mode, failed_on, launched, pending, findings, expected) in [
        ("a failed replacing save leaves no pass on the held key and keeps the other key", "save_runs_replacing", "pass",
            "", &[a][..], &[b][..], &[unusable_save][..], [&[][..], &["pass"]]),
        ("a stop mid-unit leaves no pass in that unit and keeps the units it never launched", "", "stop",
            "", &[a], &[a, b], &[stopped.as_str()], [&[][..], &["pass"]]),
        ("a unit the bound kept from launching keeps every stored result", "", "bound",
            "", &[a], &[b], &[], [&["pass"][..], &["pass"]]),
        ("a failed forget write launches nothing: store-unusable, left", "forget_passes", "pass",
            "", &[], &[a, b], &["store unusable for this call: forget_passes: store unavailable"],
            [&["pass"][..], &["pass"]]),
        ("a dispute on the held key stays whole when the replacing save fails", "save_runs_replacing", "pass",
            "h1", &[a], &[b], &[unusable_save], [&["fail", "pass"][..], &["fail", "pass"]]),
        ("a dispute across two held keys keeps the pass when the replacing save fails", "save_runs_replacing", "pass",
            "h2", &[a], &[b], &[unusable_save], [&["fail", "pass"][..], &["fail", "pass"]]),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let store = FailingStore::new(failure, "store unavailable".into());
            let cases: Vec<_> = [a, b].into_iter().map(|id| {
                let node = id.trim_start_matches("py:").to_string();
                (TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
            }).collect();
            let ids: Vec<String> = [a, b].map(String::from).to_vec();
            let run = |mut launch: Launch, mode: &str, result: &str, hash: &str| {
                let started = Mutex::new(Vec::new());
                let mut report = Report::default();
                launch.run(&store, "test", &cases, &mut report, 1, |need| need < Duration::from_secs(1), |unit| {
                    let id = &unit[0].id;
                    started.lock().unwrap().push(id.clone());
                    if mode == "stop" {
                        return Err(RunError::Bounded { message: told_to_stop(id), kept: vec![None] });
                    }
                    Ok(unit.iter().map(|_| {
                        let mut run = passed();
                        run.rows = vec![Row::new(WT, "src.rs", hash)];
                        run.outcome = result.into();
                        run
                    }).collect())
                }).unwrap();
                (started.into_inner().unwrap(), report)
            };
            let outcomes = |id: &String, keys: &BTreeSet<(String, String)>| -> Vec<String> {
                let mut found: Vec<String> = store.observations_of(&ids).unwrap().into_iter()
                    .filter(|(key, _)| key.0 == *id && keys.contains(key))
                    .flat_map(|(_, found)| found.into_iter().map(|obs| obs.outcome)).collect();
                found.sort();
                found
            };
            run(Launch::default(), "pass", "fail", "h0");
            run(Launch::default(), "pass", "pass", "h0");
            let older: BTreeSet<_> = store.observations_of(&ids).unwrap().into_keys().collect();
            if !failed_on.is_empty() {
                run(Launch::default(), "pass", "fail", failed_on);
            }
            run(Launch::default(), "pass", "pass", "h1");
            let held: BTreeSet<_> = store.observations_of(&ids).unwrap().into_keys().filter(|key| !older.contains(key)).collect();
            let per_test = if failed_on == "h2" { 2 } else { 1 };
            assert_eq!((older.len(), held.len()), (2, 2 * per_test), "{label}: older and held keys per test");
            let mut holding = BTreeMap::<String, Vec<String>>::new();
            for (test, key) in &held {
                holding.entry(test.clone()).or_default().push(key.clone());
            }
            let durations = if mode == "bound" { [(a.into(), 1), (b.into(), 100_000)].into() } else { BTreeMap::new() };
            let (started, report) = run(Launch { replacing: true, holding, durations, ..Launch::default() }, mode, "pass", "h1");
            assert_eq!(started, launched, "{label}: launched");
            let pending_ids: Vec<_> = report.pending.iter().map(|item| item.0.id.as_str()).collect();
            assert_eq!(pending_ids, pending, "{label}: left");
            assert_eq!(report.findings, findings, "{label}: findings");
            if !failure.is_empty() {
                assert_eq!(store.calls.load(SeqCst), 1, "{label}: {failure} calls");
            }
            for (id, expected) in ids.iter().zip(expected) {
                assert_eq!(outcomes(id, &held), expected, "{label}: stored on the held key for {id}");
                assert_eq!(outcomes(id, &older), ["fail", "pass"], "{label}: stored on the older key for {id}");
            }
        });
        if outcome.is_err() {
            failed.push(label);
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_pass_saved_on_one_key_this_call_does_not_spare_another_keys_pass() {
    let store = FailingStore::new("save_runs_replacing", "store unavailable".into()).sparing(1);
    let id = "py:tests/test_a.py::test_a";
    let ids = vec![id.to_string()];
    let cases = vec![(TestCase { id: id.into(), runner: "py".into(),
        kind: TestKind::Pytest { node: "tests/test_a.py::test_a".into() } }, vec![])];
    let keys = || store.observations_of(&ids).unwrap();
    let launch = |replacing, saved, hash, held: bool| {
        let held: Vec<String> = if held { keys().into_keys().map(|(_, key)| key).collect() } else { Vec::new() };
        let holding = [(id.to_string(), held)].into();
        let mut report = Report::default();
        Launch { replacing, saved, holding, ..Launch::default() }.run(&store, "test", &cases, &mut report, 1, |_| true, |unit| {
            Ok(unit.iter().map(|_| TestRun { rows: vec![Row::new(WT, "src.rs", hash)], ..passed() }).collect())
        }).unwrap();
        report
    };
    launch(false, Vec::new(), "hb", false);
    let b: BTreeSet<_> = keys().into_keys().collect();
    let saved: Vec<_> = launch(true, Vec::new(), "ha", false).ran.into_iter().map(|ran| ran.result_id).collect();
    assert!(saved.len() == 1 && !saved[0].is_empty(), "the pass on key A is saved this call: {saved:?}");
    let report = launch(true, saved, "hb", true);
    assert_eq!(report.findings, ["store unusable for this call: save_runs_replacing: store unavailable"]);
    let after = keys();
    let on = |a_side: bool| -> Vec<&str> {
        after.iter().filter(|(key, _)| b.contains(*key) != a_side).flat_map(|(_, found)| found.iter().map(|obs| obs.outcome.as_str())).collect()
    };
    assert_eq!(on(true), ["pass"], "key A keeps the pass this call saved");
    assert_eq!(on(false), Vec::<&str>::new(), "key B keeps no pre-call pass after its replacing save failed");
}
