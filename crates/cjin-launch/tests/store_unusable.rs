// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_runner::{RunError, TestRun};
use cjin_store::*;
use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use store_memory::Memory;

struct FailingStore {
    memory: Memory,
    failure: &'static str,
    failure_text: String,
    calls: AtomicUsize,
    failed: AtomicBool,
    writes_after_failure: AtomicUsize,
}

impl FailingStore {
    fn new(failure: &'static str, failure_text: String) -> Self {
        Self {
            memory: Memory::default(), failure, failure_text, calls: AtomicUsize::new(0),
            failed: AtomicBool::new(false), writes_after_failure: AtomicUsize::new(0),
        }
    }

    fn check(&self, method: &str, writes: bool) -> Result<(), String> {
        if writes && self.failed.load(SeqCst) {
            self.writes_after_failure.fetch_add(1, SeqCst);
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
    fn save_runs_made_with(&self, runs: &[SavedRun], runner: &str, tools: &[(String, String)]) -> Result<Vec<String>, String> {
        self.check(if self.failure == runner { runner } else { "save_runs_made_with" }, true)?;
        self.memory.save_runs_made_with(runs, runner, tools)
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.check("forget_test", true)?; self.memory.forget_test(test, keys)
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
    fn start_call(&self, pid: u32, started_ms: i64) -> Result<i64, String> {
        self.check("start_call", true)?; self.memory.start_call(pid, started_ms)
    }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        self.check("unclosed_calls", false)?; self.memory.unclosed_calls()
    }
    fn close_call(&self, id: i64, holder: Option<&Holder>) -> Result<(), String> {
        self.check("close_call", true)?; self.memory.close_call(id, holder)
    }
    fn prune(&self, request: &Prune) -> Result<(), String> {
        self.check("prune", true)?; self.memory.prune(request)
    }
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

#[test]
fn failing_store_checks_and_forwards_start_call_and_unclosed_calls() {
    let mut failed = Vec::new();
    for (failure, start, open) in [
        ("neither", Ok(1), Ok(vec![OpenCall { id: 1, pid: 42, started_ms: 123 }])),
        ("start_call", Err("store unavailable"), Ok(vec![])),
        ("unclosed_calls", Ok(1), Err("store unavailable")),
    ] {
        let store = FailingStore::new(failure, "store unavailable".into());
        let started = store.start_call(42, 123);
        let listed = store.unclosed_calls();
        if started != start.map_err(String::from) || listed != open.map_err(String::from) {
            failed.push((failure, started, listed));
        } else if failure == "neither" {
            assert_eq!(store.close_call(start.unwrap(), None), Ok(()));
            assert_eq!(store.unclosed_calls(), Ok(vec![]));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn failing_store_checks_and_forwards_close_call_and_prune() {
    for (failure, close, prune, open, held, spare) in [
        ("close_call", Err("store unavailable"), Ok(()), 1, None, None),
        ("prune", Ok(()), Err("store unavailable"), 0, Some("held"), Some("spare")),
        ("neither", Ok(()), Ok(()), 0, Some("held"), None),
    ] {
        let store = FailingStore::new(failure, "store unavailable".into());
        let id = store.memory.start_call(42, 1).unwrap();
        let runs = ["held", "spare"].map(|output| SavedRun {
            test: "py:a", key: "code", rows: &[], duration_ms: 1, platform: "test",
            outcome: "pass", output, caller: "test", group: None,
        });
        let ids = store.save_runs_made_with(&runs, "py", &[("python".into(), "3.11".into())]).unwrap();
        let holder = Holder {
            folder: "repo".into(), commit: Some("tip".into()), results: vec![ids[0].clone()], receipts: vec![],
        };
        let request = Prune {
            versions: vec![("py".into(), vec![("python".into(), "3.12".into())])],
            live: Some(Live { folders: vec!["repo".into()], commits: vec![] }),
        };
        assert_eq!(store.close_call(id, Some(&holder)), close.map_err(String::from), "{failure}");
        assert_eq!(store.memory.unclosed_calls().unwrap().len(), open, "{failure}");
        assert_eq!(store.prune(&request), prune.map_err(String::from), "{failure}");
        assert_eq!(store.memory.output_for(&ids[0]).unwrap().as_deref(), held, "{failure}");
        assert_eq!(store.memory.output_for(&ids[1]).unwrap().as_deref(), spare, "{failure}");
    }
}

fn passed() -> TestRun {
    TestRun {
        reason: None,
        input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
    }
}

fn exercise(store: &(dyn Store + Sync), mode: &str) -> (Result<(), String>, Report) {
    let cases: Vec<_> = ["a", "b"].into_iter().map(|name| {
        let node = format!("tests/test_{name}.py::test_{name}");
        (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let mut report = Report::default();
    let first_attempt = AtomicBool::new(true);
    let result = Launch::default().run(store, "test", &cases, &mut report, 1, |_| true, |_| None, |unit| {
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
        Ok(unit.iter().map(|_| passed()).collect())
    });
    (result, report)
}

#[test]
fn run_reports_one_store_failure_and_keeps_the_first_runners_output() {
    let cases = ["first", "second"].map(|runner| (TestCase {
        id: format!("{runner}:pair.py::A"), runner: runner.into(), kind: TestKind::Pytest { node: "pair.py::A".into() },
    }, vec![]));
    let store = FailingStore::new("second", "store unavailable".into());
    let mut report = Report::default();
    Launch::default().run(&store, "test", &cases, &mut report, 1, |_| true, |_| None, |unit| {
        Ok(unit.iter().map(|case| TestRun { output: case.id.clone(), ..passed() }).collect())
    }).unwrap();
    assert_eq!(report.findings, ["store unusable for this call: save_runs_made_with: store unavailable"]);
    assert_eq!(report.ran.len(), 2);
    for (index, output) in [(0, Some("first:pair.py::A")), (1, None)] {
        let id = &report.ran[index].result_id;
        assert_eq!(id.is_empty(), output.is_none(), "{index}");
        assert_eq!(store.output_for(id).unwrap().as_deref(), output, "{index}");
    }
}

#[test]
fn run_keeps_results_when_the_store_becomes_unusable() {
    let mut failed = Vec::new();
    let plain = "store unavailable";
    let tagged = Unusable::new("save_runs_made_with: the store's reads passed their 60 s budget").to_string();
    let (a, b) = ("py:tests/test_a.py::test_a", "py:tests/test_b.py::test_b");
    for (label, mode, method, text, findings, ran, pending) in [
        ("save_runs_made_with fails", "save_runs", "save_runs_made_with", plain,
            vec!["store unusable for this call: save_runs_made_with: store unavailable"], &[a, b][..], &[][..]),
        ("save_findings fails", "save_findings", "save_findings", plain,
            vec!["store unusable for this call: save_findings: store unavailable"], &[a, b], &[]),
        ("learn_program fails", "learn_program", "learn_program", plain,
            vec!["store unusable for this call: learn_program: store unavailable"], &[a, b], &[]),
        ("learn_program fails and every run starts a new program", "learn_always", "learn_program", plain,
            vec!["store unusable for this call: learn_program: store unavailable"], &[b], &[a]),
        ("save_pending fails", "save_pending", "save_pending", plain,
            vec!["edited", "store unusable for this call: save_pending: store unavailable"], &[b], &[a]),
        ("tagged save_runs_made_with fails", "save_runs", "save_runs_made_with", tagged.as_str(),
            vec!["store unusable for this call: save_runs_made_with: the store's reads passed their 60 s budget"], &[a, b], &[]),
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
