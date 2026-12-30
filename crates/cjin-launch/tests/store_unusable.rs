// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_runner::{Ending, RunError, RunFault, StopKind, TestRun, Unkept};
use cjin_store::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::time::{Duration, Instant};
use store_memory::Memory;

#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

mod watch_modes {
    use super::*;
    use cjin_rows::WatchMode;
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[derive(Debug, PartialEq, Eq)]
    struct Batch {
        tests: Vec<String>,
        ended_at: SystemTime,
        runner: String,
        root: String,
        tools: Vec<(String, String)>,
        files: Vec<(String, String, i64)>,
        replaced: Vec<(String, Vec<String>)>,
        kept: Vec<String>,
    }

    #[derive(Default)]
    struct Settlement(Mutex<Vec<Batch>>);

    impl RunSettlement for Settlement {
        fn save_runs_unsettled(&self, batch: UnsettledRun<'_>) -> Result<StagedRun, String> {
            let result_ids = batch.runs.iter().map(|run| format!("staged:{}", run.test)).collect();
            let mut batches = self.0.lock().unwrap();
            let id = format!("staged-run:{}", batches.len());
            batches.push(Batch {
                tests: batch.runs.iter().map(|run| run.test.to_string()).collect(),
                ended_at: batch.ended_at,
                runner: batch.runner.into(),
                root: batch.root.into(),
                tools: batch.tools.to_vec(),
                files: batch.files.iter().map(|file|
                    (file.source.into(), file.file.into(), file.duration_ms)).collect(),
                replaced: batch.replaced.to_vec(),
                kept: batch.kept.to_vec(),
            });
            Ok(StagedRun { id, result_ids })
        }

        fn withdraw_run(&self, _: &str) -> Result<(), String> { panic!("unexpected withdrawal") }
        fn settle_call(&self) -> Result<(), String> { panic!("unexpected settlement") }
        fn save_listing_unsettled(&self, _: UnsettledListing<'_>) -> Result<String, String> { panic!("unexpected listing") }
        fn withdraw_listing(&self, _: &str) -> Result<(), String> { panic!("unexpected listing withdrawal") }
    }

    fn cases(names: &[&str]) -> Vec<(TestCase, Vec<String>)> {
        names.iter().map(|name| {
            let node = format!("tests/test_watch.py::test_{name}");
            (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
        }).collect()
    }

    fn run_mode(mode: Option<WatchMode>, staged: bool) {
        let store = FailingStore::new("never", String::new());
        let settlement = Settlement::default();
        let cases = cases(&["a", "b", "c", "d"]);
        let mut report = Report::default();
        let mut launch = Launch { files: files_of(&cases), ..Launch::default() };
        if let Some(mode) = mode { launch.watch = mode; }
        let launched = Instant::now();
        let result = launch.run(
            &store, &settlement, "test", &cases, &mut report, 1,
            &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            |case| (if case.id.ends_with("test_b") || case.id.ends_with("test_d") { "root-b" } else { "root-a" }.into(),
                Some(vec![("pytest".into(), "8.3".into())])),
            |unit| Ok(unit.iter().map(|case| {
                let mut run = passed();
                let offset = Duration::from_secs(if case.id.ends_with("test_a") { 200 } else { 100 });
                run.ended_at = UNIX_EPOCH + offset;
                run.ended_monotonic = launched + offset;
                run.file_duration_ms = Some(240);
                run
            }).collect()),
        );
        assert!(result.is_ok(), "{result:?}");
        let ids: Vec<_> = report.ran.iter().map(|ran| (ran.case.id.clone(), ran.result_id.clone())).collect();
        assert_eq!(ids.iter().map(|(test, _)| test).collect::<Vec<_>>(),
            cases.iter().map(|(case, _)| &case.id).collect::<Vec<_>>());
        let batches = settlement.0.lock().unwrap();
        if staged {
            let expected = |names: &[usize], seconds, root: &str| Batch {
                tests: names.iter().map(|&i| cases[i].0.id.clone()).collect(),
                ended_at: UNIX_EPOCH + Duration::from_secs(seconds),
                runner: "py".into(), root: root.into(), tools: vec![("pytest".into(), "8.3".into())],
                files: vec![(format!("py:{root}"), "tests/test_watch.py".into(), 240)],
                replaced: vec![], kept: vec![],
            };
            assert_eq!(batches.as_slice(), [
                expected(&[1, 3], 100, "root-b"),
                expected(&[2], 100, "root-a"),
                expected(&[0], 200, "root-a"),
            ]);
            assert!(store.observations_of(&cases.iter().map(|(case, _)| case.id.clone()).collect::<Vec<_>>()).unwrap().is_empty());
            for (test, id) in &ids {
                assert_eq!(id, &format!("staged:{test}"));
                assert!(store.observation_of(id).unwrap().is_none());
            }
        } else {
            assert!(batches.is_empty());
            for (test, id) in &ids {
                assert!(!id.is_empty(), "{test}");
                assert_eq!(&store.observation_of(id).unwrap().unwrap().test, test);
            }
        }
    }

    macro_rules! mode_case {
        ($name:ident, $mode:expr, $staged:expr) => {
            #[test]
            fn $name() { run_mode($mode, $staged); }
        };
    }
    mode_case!(default_saves_immediately, None, false);
    mode_case!(off_saves_immediately, Some(WatchMode::Off), false);
    mode_case!(legacy_saves_immediately, Some(WatchMode::Legacy), false);
    mode_case!(files_stages_runs, Some(WatchMode::Files), true);
    mode_case!(directories_stages_runs, Some(WatchMode::Directories), true);

    fn refused_latch(mode: WatchMode) {
        let store = FailingStore::new("save_pending", ReadOnlyRefusal::new("save_pending").to_string());
        let settlement = Settlement::default();
        let cases = cases(&["a", "b"]);
        let mut report = Report::default();
        let mut launch = Launch { watch: mode, files: files_of(&cases), ..Launch::default() };
        let result = launch.run(
            &store, &settlement, "test", &cases, &mut report, 1,
            &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            |_| ("root-a".into(), None),
            |_| {
                let mut completed = passed();
                completed.ended_at = UNIX_EPOCH + Duration::from_secs(100);
                Err(RunError::from(Ending::Pending {
                    retry_on_change: Some(vec![Row::new(WT, "file", "after")]),
                    message: "edited".into(), unkept: Some(Unkept::Changed("x".into())),
                    tracer_fault: false, fault: None, reads: Vec::new(),
                }).with_kept(vec![Some(completed), None]))
            },
        );
        assert!(result.is_err());
        assert_eq!(store.calls.load(SeqCst), 1);
        assert!(settlement.0.lock().unwrap().is_empty());
        assert_eq!(report.ran.len(), 1);
        assert_eq!(report.ran[0].case.id, cases[0].0.id);
        assert!(report.ran[0].result_id.is_empty());
        assert_eq!(report.pending.iter().map(|(case, _)| &case.id).collect::<Vec<_>>(), vec![&cases[1].0.id]);
    }

    macro_rules! refused_case {
        ($name:ident, $mode:expr) => {
            #[test]
            fn $name() { refused_latch($mode); }
        };
    }
    refused_case!(files_refused_latch_stages_nothing, WatchMode::Files);
    refused_case!(directories_refused_latch_stages_nothing, WatchMode::Directories);
}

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

#[test]
fn failing_store_passes_build_reads_suite_with_a_failure_it_never_triggers() {
    cjin_store_contract::build_reads_suite(|| FailingStore::new("no-build-reads-method", String::new()));
}

impl Store for FailingStore {
    fn set_aside(&self) -> Option<SetAside> {
        None
    }
    fn first_commit(&self) -> Result<FirstCommit, String> {
        self.check("first_commit", false)?; self.memory.first_commit()
    }
}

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
        self.check("save_receipt_with_config", true)?;
        self.memory.save_receipt_with_config(receipt, env, config_digest)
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
    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        self.check("build_writes", false)?; self.memory.build_writes(unit)
    }
    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.check("save_build_writes", true)?; self.memory.save_build_writes(unit, files)
    }
}

impl Observations for FailingStore {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Recorded>>, String> {
        self.check("observations_of", false)?; self.memory.observations_of(tests)
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.check("unsettled_among", false)?; self.memory.unsettled_among(prefixes)
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.check("output_for", false)?; self.memory.output_for(id)
    }
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        self.check("observation_of", false)?; self.memory.observation_of(id)
    }
    fn save_runs(&self, runs: &[SavedRun], files: &[FileTime<'_>]) -> Result<Vec<String>, String> {
        self.check("save_runs", true)?; self.memory.save_runs(runs, files)
    }
    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.check(if root == self.failure { root } else { "save_runs_made_with" }, true)?;
        self.memory.save_runs_made_with(runs, runner, root, tools, files)
    }
    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.check("save_runs_replacing", true)?;
        self.memory.save_runs_replacing(runs, runner, root, tools, replaced, kept, files)
    }
    fn clear_tests(&self, tests: &[String]) -> Result<usize, String> {
        self.check("clear_tests", true)?; self.memory.clear_tests(tests)
    }
    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.check("forget_test", true)?; self.memory.forget_test(test, keys, because)
    }
}

impl RegistrationIndex for FailingStore {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        self.check("registrations_of", false)?; self.memory.registrations_of(tests)
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.check("rows_of", false)?; self.memory.rows_of(test, key)
    }
    fn file_times_of(&self, files: &[(String, String)]) -> Result<HashMap<(String, String), i64>, String> {
        self.check("file_times_of", false)?; self.memory.file_times_of(files)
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
    fn built_from(&self, kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        self.check("built_from", false)?; self.memory.built_from(kind, name, hash)
    }
}

impl Inventories for FailingStore {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.check("inventories_of", false)?; self.memory.inventories_of(source)
    }
    fn save_inventory_needing(
        &self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>, test_files: &[(String, String)],
    ) -> Result<(), String> {
        self.check("save_inventory_needing", true)?; self.memory.save_inventory_needing(source, key, rows, tests, ignored, needs_features, test_files)
    }
    fn save_failed_inventory(&self, source: &str, key: &str, rows: &[Row], failure: &str) -> Result<(), String> {
        self.check("save_failed_inventory", true)?; self.memory.save_failed_inventory(source, key, rows, failure)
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
    fn start_call(&self, start: &CallStart) -> Result<(), String> {
        self.check("start_call", true)?; self.memory.start_call(start)
    }
    fn close_call(&self, holder: Option<&Holder>) -> Result<(), String> {
        self.check("close_call", true)?; self.memory.close_call(holder)
    }
    fn hold_answered(&self, results: &[String], receipts: &[String], listings: &[(String, String)]) -> Result<(), String> {
        self.check("hold_answered", true)?; self.memory.hold_answered(results, receipts, listings)
    }
    fn prune(&self, prune: &Prune) -> Result<(), String> {
        self.check("prune", true)?; self.memory.prune(prune)
    }
    fn prune_all(&self, prune: &Prune) -> Result<Pruned, String> {
        self.check("prune_all", true)?; self.memory.prune_all(prune)
    }
    fn prune_after_stop(&self, prune: &Prune) -> Result<(), String> {
        self.check("prune_after_stop", true)?; self.memory.prune_after_stop(prune)
    }
    fn read_budget_passed(&self) -> bool {
        self.memory.read_budget_passed()
    }
    fn read_window(&self, total: Duration) -> bool {
        self.memory.read_window(total)
    }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        self.check("unclosed_calls", false)?; self.memory.unclosed_calls()
    }
    fn unread_calls(&self) -> Vec<Unread> {
        self.memory.unread_calls()
    }
}

fn passed() -> TestRun {
    TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None,
        input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None,
        untracked: Vec::new(), fault: None,
    }
}

#[test]
fn a_runner_that_shuts_the_permit_mid_batch_leaves_later_units_pending_and_names_the_store_fault() {
    use cjin_runner::Permit;
    let store = Memory::default();
    let cases: Vec<_> = ["a", "b"].into_iter().map(|name| {
        let node = format!("tests/test_{name}.py::test_{name}");
        (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let mut report = Report::default();
    let calls = AtomicUsize::new(0);
    let result = Launch { files: files_of(&cases), ..Launch::default() }.run(
        &store, &store, "test", &cases, &mut report, 1, &permit, |_| (".".into(), None), |unit| {
            calls.fetch_add(1, SeqCst);
            permit.start(unit)?;
            permit.started();
            let now = Instant::now();
            permit.shut(now);
            let cause = "store unusable for this call: read failed";
            let fault = cjin_cases::ToolFault::new("store-not-ready", "The same command once the store is ready; if it stays slow, cjin prune first");
            Err(RunError::from(Ending::Fatal(cause.into())).with_fault(Some(cjin_runner::MetFault {
                fault, cause: cause.into(), met: now,
            })).with_kept(vec![Some(passed())]))
        },
    );
    assert_eq!(calls.load(SeqCst), 1);
    assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ["py:tests/test_b.py::test_b"]);
    assert_eq!(report.ran.iter().map(|ran| ran.case.id.as_str()).collect::<Vec<_>>(), ["py:tests/test_a.py::test_a"]);
    assert!(store.observations_of(&["py:tests/test_a.py::test_a".into()]).unwrap().is_empty());
    assert!(matches!(result, Err(RunFault::Failed(ref line)) if line.contains("store-not-ready") && line.contains("store unusable for this call: read failed")));
}

fn exercise(store: &(dyn Store + Sync), mode: &str) -> (Result<(), RunFault>, Report, usize) {
    let cases: Vec<_> = ["a", "b"].into_iter().map(|name| {
        let node = format!("tests/test_{name}.py::test_{name}");
        (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let mut report = Report::default();
    let first_attempt = AtomicBool::new(true);
    let launches = AtomicUsize::new(0);
    let result = Launch { files: files_of(&cases), ..Launch::default() }.run(store, &Memory::default(), "test", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        launches.fetch_add(1, SeqCst);
        if unit[0].id == "py:tests/test_a.py::test_a" {
            let learned = mode == "learn_always" || (mode == "learn_program" && first_attempt.swap(false, SeqCst));
            if learned {
                return Err(RunError::from(Ending::Learned(vec!["app/bin/tool".into()])));
            }
            if mode == "save_pending" {
                return Err(RunError::from(Ending::Pending {
                    retry_on_change: Some(vec![Row::new(WT, "file", "after")]),
                    message: "edited".into(), unkept: Some(Unkept::Changed("x".into())), tracer_fault: false, fault: None, reads: Vec::new(),
                }));
            }
        }
        Ok(unit.iter().map(|case| {
            let mut run = passed();
            if mode == "fail_save_runs" && case.id == "py:tests/test_a.py::test_a" {
                run.outcome = "fail".into();
            }
            if mode == "save_findings" && case.id == "py:tests/test_a.py::test_a" {
                run.leftovers = vec!["out.txt".into()];
            }
            run
        }).collect())
    });
    (result, report, launches.load(SeqCst))
}

#[test]
fn read_only_refusal_outranks_later_ended_run() {
    let store = FailingStore::new("save_runs_made_with", ReadOnlyRefusal::new("save_runs_made_with").to_string());
    let cases: Vec<_> = ["a", "b"].into_iter().map(|name| {
        let node = format!("tests/test_{name}.py::test_{name}");
        (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let mut launch = Launch::default();
    let mut report = Report::default();
    let b_started = AtomicBool::new(false);
    launch.files = files_of(&cases);
    let result = launch.run(&store, &store.memory, "test", &cases, &mut report, 2, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        let is_b = unit[0].id == "py:tests/test_b.py::test_b";
        if is_b { b_started.store(true, SeqCst); }
        let deadline = Instant::now() + Duration::from_secs(10);
        while if is_b { !store.failed.load(SeqCst) } else { !b_started.load(SeqCst) } {
            assert!(Instant::now() < deadline, "parallel test synchronization timed out");
            std::thread::yield_now();
        }
        if is_b {
            return Err(RunFault::Stopped(StopKind::Ended, "told to stop".into()).into());
        }
        Ok(vec![passed()])
    });
    assert_eq!(result, Err(RunFault::Failed("store opened read-only, write refused: save_runs_made_with".into())));
    assert_eq!(launch.stopped, 1);
    assert_eq!(report.faults, vec![cjin_cases::ToolFault::new("internal", "the tests run by their own tool, without Jin")]);
}

#[test]
fn a_store_that_failed_in_one_level_keeps_every_later_level_from_launching() {
    use cjin_runner::Permit;
    let store = FailingStore::new("save_runs_made_with", ReadOnlyRefusal::new("save_runs_made_with").to_string());
    let case = |name: &str| {
        let node = format!("tests/test_{name}.py::test_{name}");
        (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    };
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let launched = std::sync::Mutex::new(Vec::new());
    let run = |unit: &[&TestCase]| {
        permit.start(unit)?;
        permit.started();
        launched.lock().unwrap().push(unit[0].id.clone());
        Ok(vec![passed()])
    };
    let first = [case("a")];
    let mut report = Report::default();
    let result = Launch { files: files_of(&first), ..Launch::default() }
        .run(&store, &store.memory, "test", &first, &mut report, 1, &permit, |_| (".".into(), None), run);
    assert_eq!(result, Err(RunFault::Failed(ReadOnlyRefusal::new("save_runs_made_with").to_string())));
    let shut = permit.shut_at().expect("the failed write shut the permit");
    let second = [case("b")];
    let mut report = Report::default();
    let result = Launch { files: files_of(&second), ..Launch::default() }
        .run(&store, &store.memory, "test", &second, &mut report, 1, &permit, |_| (".".into(), None), run);
    assert_eq!(result, Ok(()));
    assert_eq!(*launched.lock().unwrap(), ["py:tests/test_a.py::test_a"]);
    assert_eq!(permit.count(), 1);
    assert_eq!(permit.shut_at(), Some(shut));
    assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ["py:tests/test_b.py::test_b"]);
}

#[test]
fn write_refusal_before_bound_keeps_the_later_bound() {
    if std::env::var_os("CJIN_TEST_WRITE_REFUSAL_BOUND_CHILD").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "write_refusal_before_bound_keeps_the_later_bound", "--nocapture"])
            .env("CJIN_TEST_WRITE_REFUSAL_BOUND_CHILD", "1")
            .status().unwrap();
        assert!(status.success(), "isolated bound case failed");
        return;
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    cjin_runner::bound_invocation(deadline);
    let store = FailingStore::new("save_runs_made_with", ReadOnlyRefusal::new("save_runs_made_with").to_string());
    let cases: Vec<_> = ["a", "b"].into_iter().map(|name| {
        let node = format!("tests/test_{name}.py::test_{name}");
        (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let mut launch = Launch { files: files_of(&cases), ..Launch::default() };
    let mut report = Report::default();
    let b_started = AtomicBool::new(false);
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let result = launch.run(&store, &store.memory, "test", &cases, &mut report, 2, &permit, |_| (".".into(), None), |unit| {
        let is_b = unit[0].id == "py:tests/test_b.py::test_b";
        if is_b { b_started.store(true, SeqCst); }
        while if is_b { cjin_runner::Permit::shut_at(&permit).is_none() } else { !b_started.load(SeqCst) } {
            assert!(Instant::now() < deadline, "refusal was not met before the bound");
            std::thread::yield_now();
        }
        if is_b {
            std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
        }
        Ok(vec![passed()])
    });
    let refused_at = cjin_runner::Permit::shut_at(&permit).unwrap();
    assert!(refused_at < deadline);
    assert!(Instant::now() >= deadline);
    assert_eq!(result, Err(RunFault::Failed("store opened read-only, write refused: save_runs_made_with".into())));
    assert!(matches!(launch.end, Some(RunFault::Stopped(StopKind::Bound, _))));
}

#[test]
fn run_keeps_results_when_the_store_is_not_ready() {
    let mut failed = Vec::new();
    let plain = "store unavailable";
    let tagged = Unusable::new("save_runs_made_with: the store's reads passed their 60 s budget").to_string();
    let (a, b) = ("py:tests/test_a.py::test_a", "py:tests/test_b.py::test_b");
    for (label, mode, method, text, findings, ran, pending, calls, writes_after, expected_result, launches) in [
        ("store-not-ready: save_runs_made_with fails", "save_runs", "save_runs_made_with", plain.into(),
            vec!["store unusable for this call: save_runs_made_with: store unavailable"], &[a][..], &[b][..], 1, 0, Ok(()), 1),
        ("store-not-ready: save_findings fails", "save_findings", "save_findings", plain.into(),
            vec!["py:tests/test_a.py::test_a left behind out.txt. Remove test outputs before returning.",
                "store unusable for this call: save_findings: store unavailable"], &[a], &[b], 1, 0, Ok(()), 1),
        ("store-not-ready: learn_program fails", "learn_program", "learn_program", plain.into(),
            vec!["store unusable for this call: learn_program: store unavailable"], &[], &[a, b], 1, 0, Ok(()), 1),
        ("store-not-ready: learn_program fails and every run starts a new program", "learn_always", "learn_program", plain.into(),
            vec!["store unusable for this call: learn_program: store unavailable"], &[], &[a, b], 1, 0, Ok(()), 1),
        ("store-not-ready: save_pending fails", "save_pending", "save_pending", plain.into(),
            vec!["x changed while py:tests/test_a.py::test_a ran; tests left: py:tests/test_a.py::test_a (1).",
                "store unusable for this call: save_pending: store unavailable"], &[], &[a, b], 1, 0, Ok(()), 1),
        ("store-not-ready: tagged save_runs_made_with fails", "save_runs", "save_runs_made_with", tagged,
            vec!["store unusable for this call: save_runs_made_with: the store's reads passed their 60 s budget"], &[a], &[b], 1, 0, Ok(()), 1),
        ("read-only refusal: save_runs_made_with refused", "save_runs", "save_runs_made_with",
            ReadOnlyRefusal::new("save_runs_made_with").to_string(), vec![], &[a], &[b], 1, 0,
            Err(RunFault::Failed(ReadOnlyRefusal::new("save_runs_made_with").to_string())), 1),
        ("read-only refusal: no save_findings after save_runs_made_with refused", "save_findings", "save_runs_made_with",
            ReadOnlyRefusal::new("save_runs_made_with").to_string(),
            vec!["py:tests/test_a.py::test_a left behind out.txt. Remove test outputs before returning."], &[a], &[b], 1, 0,
            Err(RunFault::Failed(ReadOnlyRefusal::new("save_runs_made_with").to_string())), 1),
        ("read-only refusal: save_findings refused", "save_findings", "save_findings",
            ReadOnlyRefusal::new("save_findings").to_string(),
            vec!["py:tests/test_a.py::test_a left behind out.txt. Remove test outputs before returning."], &[a], &[b], 1, 0,
            Err(RunFault::Failed(ReadOnlyRefusal::new("save_findings").to_string())), 1),
        ("read-only refusal: learn_program refused", "learn_program", "learn_program",
            ReadOnlyRefusal::new("learn_program").to_string(), vec![], &[], &[a, b], 1, 0,
            Err(RunFault::Failed(ReadOnlyRefusal::new("learn_program").to_string())), 1),
        ("read-only refusal: learn_program refused and every run starts a new program", "learn_always", "learn_program",
            ReadOnlyRefusal::new("learn_program").to_string(), vec![], &[], &[a, b], 1, 0,
            Err(RunFault::Failed(ReadOnlyRefusal::new("learn_program").to_string())), 1),
        ("read-only refusal: save_pending refused", "save_pending", "save_pending",
            ReadOnlyRefusal::new("save_pending").to_string(),
            vec!["x changed while py:tests/test_a.py::test_a ran; tests left: py:tests/test_a.py::test_a (1)."], &[], &[a, b], 1, 0,
            Err(RunFault::Failed(ReadOnlyRefusal::new("save_pending").to_string())), 1),
        ("read-only refusal: run's Err is the raw refusal text, untagged", "save_runs", "save_runs_made_with",
            ReadOnlyRefusal::new("save_runs_made_with").to_string(), vec![], &[a], &[b], 1, 0,
            Err(RunFault::Failed("store opened read-only, write refused: save_runs_made_with".into())), 1),
        ("read-only refusal: failing test remains reported", "fail_save_runs", "save_runs_made_with",
            ReadOnlyRefusal::new("save_runs_made_with").to_string(), vec![], &[a], &[b], 1, 0,
            Err(RunFault::Failed(ReadOnlyRefusal::new("save_runs_made_with").to_string())), 1),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let store = FailingStore::new(method, text);
            let (result, report, actual_launches) = exercise(&store, mode);
            assert_eq!(result, expected_result, "{label}: result");
            if expected_result.is_ok() {
                assert_eq!(report.refusal, None, "{label}: refusal");
            }
            let ran_ids: Vec<_> = report.ran.iter().map(|item| item.case.id.as_str()).collect();
            let pending_ids: Vec<_> = report.pending.iter().map(|item| item.0.id.as_str()).collect();
            assert_eq!(ran_ids, ran, "{label}: ran");
            assert_eq!(pending_ids, pending, "{label}: pending");
            assert_eq!(report.findings, findings, "{label}: findings");
            assert_eq!(actual_launches, launches, "{label}: launches");
            assert!(report.findings.iter().all(|line| !line.contains("write refused")), "{label}: refusal in findings");
            if mode == "fail_save_runs" {
                assert_eq!(report.ran[0].outcome, "fail", "{label}: outcome");
            }
            assert_eq!(store.calls.load(SeqCst), calls, "{label}: {method} calls");
            assert_eq!(store.writes_after_failure.load(SeqCst), writes_after, "{label}: writes after failure");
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
fn run_finishes_tests_already_running_after_read_only_refusal() {
    let store = FailingStore::new("save_runs_made_with", ReadOnlyRefusal::new("save_runs_made_with").to_string());
    let cases: Vec<_> = ["a", "b"].into_iter().map(|name| {
        let node = format!("tests/test_{name}.py::test_{name}");
        (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let b_started = AtomicBool::new(false);
    let launches = AtomicUsize::new(0);
    let mut report = Report::default();
    let result = Launch { files: files_of(&cases), ..Launch::default() }.run(&store, &store.memory, "test", &cases, &mut report, 2, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        launches.fetch_add(1, SeqCst);
        let is_a = unit[0].id == "py:tests/test_a.py::test_a";
        if !is_a { b_started.store(true, SeqCst); }
        let deadline = Instant::now() + Duration::from_secs(10);
        while if is_a { !b_started.load(SeqCst) } else { !store.failed.load(SeqCst) } {
            assert!(Instant::now() < deadline, "parallel test synchronization timed out");
            std::thread::yield_now();
        }
        Ok(unit.iter().map(|_| passed()).collect())
    });
    assert_eq!(result, Err(RunFault::Failed(ReadOnlyRefusal::new("save_runs_made_with").to_string())));
    let ran: BTreeSet<_> = report.ran.iter().map(|item| item.case.id.as_str()).collect();
    assert_eq!(ran, BTreeSet::from(["py:tests/test_a.py::test_a", "py:tests/test_b.py::test_b"]));
    assert!(report.pending.is_empty());
    assert!(report.findings.iter().all(|line| !line.contains("write refused")));
    assert_eq!(store.calls.load(SeqCst), 1);
    assert_eq!(store.writes_after_failure.load(SeqCst), 0);
    assert_eq!(launches.load(SeqCst), 2);
}

#[test]
fn run_writes_nothing_after_another_unit_shut_the_store() {
    let mut failed = Vec::new();
    let (a, b) = ("py:tests/test_a.py::test_a", "py:tests/test_b.py::test_b");
    let (_, _, learned_launches) = exercise(&Memory::default(), "learn_always");
    for (label, method, ran, pending, findings, expected_launches) in [
        ("pending after refusal", "save_pending", &[][..], &[a, b][..], vec![
            "x changed while py:tests/test_a.py::test_a ran; tests left: py:tests/test_a.py::test_a (1).",
            "x changed while py:tests/test_b.py::test_b ran; tests left: py:tests/test_b.py::test_b (1).",
        ], 2),
        ("learned after refusal", "save_runs_made_with", &[a][..], &[b][..], vec![], learned_launches),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let refusal = ReadOnlyRefusal::new(method).to_string();
            let store = FailingStore::new(method, refusal.clone());
            let cases: Vec<_> = ["a", "b"].into_iter().map(|name| {
                let node = format!("tests/test_{name}.py::test_{name}");
                (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
            }).collect();
            let b_ready = AtomicBool::new(false);
            let b_runs = AtomicUsize::new(0);
            let launches = AtomicUsize::new(0);
            let mut report = Report::default();
            let result = Launch { files: files_of(&cases), ..Launch::default() }.run(&store, &store.memory, "test", &cases, &mut report, 2, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
                launches.fetch_add(1, SeqCst);
                let is_a = unit[0].id == a;
                if !is_a && (method == "save_pending" || b_runs.fetch_add(1, SeqCst) + 2 == learned_launches) {
                    b_ready.store(true, SeqCst);
                }
                let deadline = Instant::now() + Duration::from_secs(10);
                while if is_a { !b_ready.load(SeqCst) } else { b_ready.load(SeqCst) && !store.failed.load(SeqCst) } {
                    assert!(Instant::now() < deadline, "parallel test synchronization timed out");
                    std::thread::yield_now();
                }
                if method == "save_pending" {
                    return Err(RunError::from(Ending::Pending {
                        retry_on_change: Some(vec![Row::new(WT, "file", "after")]),
                        message: "edited".into(), unkept: Some(Unkept::Changed("x".into())), tracer_fault: false, fault: None, reads: Vec::new(),
                    }));
                }
                if is_a { Ok(vec![passed()]) } else { Err(RunError::from(Ending::Learned(vec!["app/bin/tool".into()]))) }
            });
            assert_eq!(result, Err(RunFault::Failed(refusal)), "{label}: result");
            let ran_ids: Vec<_> = report.ran.iter().map(|item| item.case.id.as_str()).collect();
            let pending_ids: Vec<_> = report.pending.iter().map(|item| item.0.id.as_str()).collect();
            assert_eq!(ran_ids, ran, "{label}: ran");
            assert_eq!(pending_ids, pending, "{label}: pending");
            assert_eq!(report.findings, findings, "{label}: findings");
            assert_eq!(store.calls.load(SeqCst), 1, "{label}: {method} calls");
            assert_eq!(store.writes_after_failure.load(SeqCst), 0, "{label}: writes after failure");
            assert_eq!(launches.load(SeqCst), expected_launches, "{label}: launches");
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
fn failed_versioned_save_keeps_earlier_ids_and_stops_later_groups() {
    let store = FailingStore::new("second", "unavailable".into());
    let cases = ["first", "second", "third"].map(|id| {
        let kind = TestKind::Pytest { node: format!("same.py::{id}") };
        (TestCase { id: id.into(), runner: "py".into(), kind }, vec![])
    });
    let mut report = Report::default();
    Launch { files: files_of(&cases), ..Launch::default() }.run(&store, &store.memory, "test", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        |case| (if case.id == "first" { ".".to_string() } else { case.id.clone() }, None),
        |unit| Ok(unit.iter().map(|_| passed()).collect()),
    ).unwrap();
    assert_eq!(report.findings, ["store unusable for this call: save_runs_made_with: unavailable"]);
    assert_eq!(report.ran.iter().map(|run| run.result_id.is_empty()).collect::<Vec<_>>(), [false, true, true]);
    assert_eq!(store.calls.load(SeqCst), 1);
    assert_eq!(store.writes_after_failure.load(SeqCst), 0);
}
