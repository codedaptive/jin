// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, DefaultBase, Runners, World};
use cjin_report::{LateFault, Report};
use cjin_runner::{Chain, Discovery, Ending, ListingError, MetFault, RunError, RunFault, Runner, StopKind, TestRun};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use stand_ins::Repo;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source { Finish, FinishAfterBound, FinishNoWork, ListingEarly, ListingLate, ListingLateThenEarlyDrain, ListingSameEarly, ListingSameLate, ListingDifferent, Prepare, PrepareAfterBound, PrepareUnfinished, RunUnfinished, RunFatal, RunNoTemp, Feedback, TracerWhole, TracerWholeTwice, TracerWholeFeedback, TracerStopped, TracerUnkept }

struct Faulting<'a> {
    inner: &'a dyn Runners,
    source: Source,
    fault: Mutex<MetFault>,
    early_fault: MetFault,
    stopped: &'a AtomicBool,
    tracer_listed: AtomicBool,
    finished: AtomicBool,
}

impl Runners for Faulting<'_> {
    fn runner(&self, _: &str) -> &dyn Runner { self }
    fn finish(&self) {
        if self.source == Source::FinishNoWork {
            cjin_runner::bound_invocation(Instant::now());
            *self.fault.lock().unwrap() = MetFault::new("pytest", "list", "wait failed", "wait-error", Instant::now());
        }
        self.finished.store(true, Ordering::SeqCst);
    }
    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, RunError> {
        if self.source == Source::PrepareUnfinished {
            return Err(RunError::from(Ending::Unfinished { message: "prepare unfinished".into() }).with_kept(vec![]).with_fault(Some(self.fault.lock().unwrap().clone())));
        }
        if matches!(self.source, Source::Prepare | Source::PrepareAfterBound) {
            if self.source == Source::PrepareAfterBound {
                cjin_runner::bound_invocation(Instant::now());
                *self.fault.lock().unwrap() = MetFault::new("pytest", "list", "wait failed", "wait-error", Instant::now());
            }
            return Err(RunError::from(Ending::Bounded { message: "prepare bounded".into(), stop: StopKind::Bound }).with_kept(vec![]).with_fault(Some(self.fault.lock().unwrap().clone())));
        }
        self.inner.prepare(cases, jobs)
    }
}

impl Runner for Faulting<'_> {
    fn tool_versions(&self, config: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.inner.runner(&config.kind).tool_versions(config, root)
    }
    fn list(&self, config: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        if matches!((self.source, root),
            (Source::TracerWhole, "b")
            | (Source::TracerWholeTwice, "a" | "b")
            | (Source::TracerWholeFeedback, "top/test_loose.py")) {
            self.tracer_listed.store(true, Ordering::SeqCst);
            let fault = self.fault.lock().unwrap().clone();
            return Err(ListingError::Pending {
                message: "trace lost".into(), tracer_reason: Some(fault.cause.clone()), tests: vec![], stop: None,
                faults: vec![fault], unkept: None,
            });
        }
        if self.source == Source::TracerUnkept && root == "b" {
            self.tracer_listed.store(true, Ordering::SeqCst);
            let fault = self.fault.lock().unwrap().clone();
            return Err(ListingError::Pending {
                message: "b/src.py changed while Listing b ran; tests left: none (0).".into(),
                tracer_reason: Some(fault.cause.clone()), tests: vec![], stop: None,
                faults: vec![fault], unkept: Some(cjin_runner::Unkept::Changed("b/src.py".into())),
            });
        }
        if (matches!(self.source, Source::ListingEarly | Source::ListingLate | Source::ListingLateThenEarlyDrain | Source::ListingSameEarly | Source::ListingSameLate | Source::ListingDifferent | Source::TracerStopped) && root == "b")
            || (self.source == Source::Feedback && root == "top/test_loose.py") {
            self.stopped.store(true, Ordering::SeqCst);
            if self.source == Source::TracerStopped {
                self.tracer_listed.store(true, Ordering::SeqCst);
            }
            let bound = if self.source == Source::ListingEarly {
                Instant::now() + Duration::from_secs(60)
            } else {
                Instant::now()
            };
            cjin_runner::bound_invocation(bound);
            if self.source != Source::ListingEarly {
                *self.fault.lock().unwrap() = MetFault::new("pytest", "list", "wait failed", "wait-error", bound);
            }
            let mut faults = vec![self.fault.lock().unwrap().clone()];
            if matches!(self.source, Source::ListingSameEarly | Source::ListingDifferent) {
                faults.push(self.early_fault.clone());
            }
            if self.source == Source::ListingSameLate {
                faults.insert(0, MetFault::new("pytest", "list", "wait failed later", "wait-error", bound + Duration::from_secs(1)));
            }
            if self.source == Source::ListingDifferent {
                let (fault, cause) = cjin_cases::ToolFault::no_temp_folder(Path::new("/tmp"), &std::io::Error::other("denied"));
                faults.push(MetFault { fault, cause, met: self.early_fault.met });
            }
            return Err(ListingError::Pending {
                message: format!("py:{root} listing was stopped at the bound --within gave this invocation"),
                tracer_reason: (self.source == Source::TracerStopped).then(|| faults[0].cause.clone()),
                tests: vec![], stop: Some(StopKind::Bound), faults, unkept: None,
            });
        }
        self.inner.runner(&config.kind).list(config, root)
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        if self.source == Source::RunNoTemp {
            let (fault, cause) = cjin_cases::ToolFault::no_temp_folder(Path::new("/tmp"), &std::io::Error::other("denied"));
            let met = MetFault { fault, cause: cause.clone(), met: Instant::now() };
            *self.fault.lock().unwrap() = met.clone();
            return Err(RunError::from(Ending::Pending {
                message: cause, fault: None, tracer_fault: false, unkept: None, retry_on_change: None, reads: vec![],
            }).with_fault(Some(met)));
        }
        let mut runs = self.inner.runner("pytest").run_file(cases)?;
        if matches!(self.source, Source::RunUnfinished | Source::RunFatal) {
            for run in &mut runs {
                run.outcome = "error".into();
                run.why = "the runner did not run exactly one test: 1 skipped".into();
            }
            let ending = if self.source == Source::RunFatal {
                Ending::Fatal(cjin_cases::ToolFault::store_not_ready()
                    .error("store unusable for this call: disk I/O error"))
            } else {
                Ending::Unfinished { message: "run unfinished".into() }
            };
            let fault = matches!(self.source, Source::RunUnfinished | Source::RunFatal).then(|| self.fault.lock().unwrap().clone());
            return Err(RunError::from(ending).with_kept(runs.into_iter().map(Some).collect()).with_fault(fault));
        }
        Ok(runs)
    }
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.runner("pytest").stored_file_of(case)
    }
    fn chain(&self, case: &TestCase) -> Chain { self.inner.runner("pytest").chain(case) }
    fn faults_left(&self) -> Vec<MetFault> {
        if self.source == Source::ListingLateThenEarlyDrain && self.finished.load(Ordering::SeqCst) {
            return vec![self.early_fault.clone()];
        }
        if matches!(self.source, Source::Finish | Source::FinishAfterBound | Source::FinishNoWork) && self.finished.load(Ordering::SeqCst) {
            vec![self.fault.lock().unwrap().clone()]
        } else {
            vec![]
        }
    }
}

fn check_carried(source: Source) {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "b".into()];
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    if matches!(source, Source::Feedback | Source::TracerWholeFeedback) {
        repo.roots.push("top".into());
        repo.levels = Some(vec!["zut".into(), "zit".into()]);
        repo.undeclared.push("top/test_loose.py".into());
        repo.base.insert("top/test_loose.py".into(), "1".into());
        repo.edit("top/test_loose.py", "2");
    }
    let bound = Instant::now();
    if source == Source::FinishAfterBound {
        cjin_runner::bound_invocation(bound);
    }
    let fault = MetFault::new("pytest", "list", "wait failed", "wait-error", Instant::now());
    let early_fault = MetFault::new("pytest", "list", "wait failed", "wait-error", Instant::now() - Duration::from_secs(1));
    let stopped = AtomicBool::new(false);
    repo.with_fits(|_| !stopped.load(Ordering::SeqCst), |world| {
        let runners = Faulting {
            inner: world.runners, source, fault: Mutex::new(fault.clone()), early_fault,
            stopped: &stopped, tracer_listed: AtomicBool::new(false), finished: AtomicBool::new(false),
        };
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zut".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(), include_ignored: false,
            plan: false, full: true, because: "asked".into(), jobs: 1, default_base: DefaultBase::None };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report);
        if matches!(source, Source::ListingEarly | Source::ListingLate | Source::ListingLateThenEarlyDrain | Source::ListingSameEarly | Source::ListingSameLate | Source::ListingDifferent | Source::Feedback | Source::TracerStopped) {
            assert!(runners.stopped.load(Ordering::SeqCst), "faulting listing was not reached: {}", report.text());
        }
        let fault = runners.fault.lock().unwrap().clone();
        if matches!(source, Source::TracerWhole | Source::TracerWholeTwice | Source::TracerWholeFeedback | Source::TracerStopped | Source::TracerUnkept) {
            assert!(runners.tracer_listed.load(Ordering::SeqCst), "faulting listing was not reached: {}", report.text());
            assert!(!report.faults.contains(&fault.fault), "{}", report.text());
            assert!(report.late_faults.iter().all(|late| late.fault != fault.fault), "{}", report.text());
            assert_eq!(report.findings.iter().filter(|finding| **finding == fault.cause).count(), 1, "{}", report.text());
        } else {
            assert!(report.faults.contains(&fault.fault), "{}", report.text());
            if source == Source::FinishAfterBound {
                assert_eq!(report.late_faults.iter().map(|late| late.fault.reason.as_str()).collect::<Vec<_>>(), vec!["wait-error"], "{}", report.text());
                assert!(report.late_faults.iter().all(|late| late.fault == fault.fault && late.met >= bound), "{}", report.text());
            } else {
                let late = if matches!(source, Source::ListingLate | Source::ListingSameLate | Source::Feedback | Source::PrepareAfterBound) {
                    vec![LateFault { fault: fault.fault, met: fault.met }]
                } else {
                    vec![]
                };
                assert_eq!(report.late_faults, late, "{}", report.text());
            }
        }
        if matches!(source, Source::ListingSameEarly | Source::ListingSameLate | Source::ListingDifferent) {
            assert_eq!(report.faults.iter().filter(|f| f.reason == "wait-error").count(), 1, "{}", report.text());
            assert_eq!(report.text().lines().filter(|line| line.contains("tool fault: wait-error;")).count(), 1, "{}", report.text());
        }
        if source == Source::ListingDifferent {
            assert_eq!(report.faults.iter().filter(|f| f.reason == "no-temp-folder").count(), 1, "{}", report.text());
            assert_eq!(report.text().lines().filter(|line| line.contains("tool fault: no-temp-folder;")).count(), 1, "{}", report.text());
        }
        if source == Source::RunNoTemp {
            assert!(!report.pending.is_empty(), "{}", report.text());
            assert_eq!(report.faults.iter().filter(|f| f.reason == "no-temp-folder").count(), 1, "{}", report.text());
            assert_eq!(report.text().lines().filter(|line| line.contains("tool fault: no-temp-folder;")).count(), 1, "{}", report.text());
        }
        if source == Source::ListingLateThenEarlyDrain {
            assert!(report.remaining > 0 || report.total_unknown, "{}", report.text());
            assert_eq!(report.faults.iter().filter(|f| f.reason == runners.early_fault.fault.reason).count(), 1, "{}", report.text());
            assert_eq!(report.exit, 4, "{}", report.text());
        }
        if source == Source::FinishNoWork {
            assert_eq!(report.remaining, 0, "{}", report.text());
            assert!(!report.total_unknown, "{}", report.text());
            assert_eq!(report.exit, 4, "{}", report.text());
        }
        if matches!(source, Source::Prepare | Source::PrepareAfterBound) {
            assert_eq!(result, Err(RunFault::Stopped(StopKind::Bound, "prepare bounded".into())), "{}", report.text());
        }
        if source == Source::PrepareUnfinished {
            assert_eq!(result, Err(RunFault::Failed("prepare unfinished".into())), "{}", report.text());
            assert!(report.findings.contains(&"pytest: list: wait failed".to_string()), "{}", report.text());
        }
        if matches!(source, Source::RunUnfinished | Source::RunFatal) {
            assert!(!report.ran.is_empty(), "{}", report.text());
            for ran in &report.ran {
                assert_eq!(ran.outcome, "skipped", "{}", report.text());
            }
        }
    });
}

macro_rules! cases {
    ($($name:ident: $source:expr),+ $(,)?) => {
        $(#[test] fn $name() {
            if std::env::var_os("CJIN_MET_FAULT_CHILD").is_some() {
                check_carried($source);
                return;
            }
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", stringify!($name), "--nocapture"])
                .env("CJIN_MET_FAULT_CHILD", "1")
                .output().unwrap();
            assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        })+
    };
}

cases! {
    fault_left_after_finish: Source::Finish,
    fault_left_after_bound: Source::FinishAfterBound,
    fault_left_after_bound_no_work: Source::FinishNoWork,
    listing_pending_before_bound: Source::ListingEarly,
    listing_pending_at_bound: Source::ListingLate,
    late_listing_fault_then_early_drained_fault: Source::ListingLateThenEarlyDrain,
    listing_same_reason_early_wins: Source::ListingSameEarly,
    listing_same_reason_earliest_late_wins: Source::ListingSameLate,
    listing_distinct_reasons_are_carried: Source::ListingDifferent,
    bounded_prepare_error: Source::Prepare,
    prepare_error_after_bound: Source::PrepareAfterBound,
    unfinished_prepare_error: Source::PrepareUnfinished,
    unfinished_kept_run_is_claimed: Source::RunUnfinished,
    fatal_kept_run_is_claimed: Source::RunFatal,
    failed_run_mark_is_pending_with_one_fault: Source::RunNoTemp,
    feedback_listing_at_bound: Source::Feedback,
    tracer_fault_on_whole_listing_is_a_finding: Source::TracerWhole,
    tracer_fault_on_two_whole_listings_is_one_finding: Source::TracerWholeTwice,
    tracer_fault_on_whole_feedback_listing_is_a_finding: Source::TracerWholeFeedback,
    tracer_fault_on_stopped_listing_is_a_finding: Source::TracerStopped,
    tracer_fault_on_unkept_listing_is_a_finding: Source::TracerUnkept,
}
