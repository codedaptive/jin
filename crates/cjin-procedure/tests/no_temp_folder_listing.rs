// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase, ToolFault};
use cjin_procedure::{Ask, Runners, World};
use cjin_report::Report;
use cjin_runner::{Chain, Discovery, ListingError, MetFault, RunError, RunFault, Runner, TestRun};
use stand_ins::Repo;
use std::path::Path;
use std::time::{Duration, Instant};

struct Faulting<'a>(&'a dyn Runners, bool, bool, bool);

impl Runners for Faulting<'_> {
    fn runner(&self, _: &str) -> &dyn Runner { self }
    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<std::collections::BTreeSet<String>, RunError> {
        self.0.prepare(cases, jobs)
    }
}

impl Runner for Faulting<'_> {
    fn tool_versions(&self, config: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.0.runner("pytest").tool_versions(config, root)
    }
    fn ting_not_ready(&self) -> Option<cjin_ting::TingError> {
        self.0.runner("pytest").ting_not_ready()
    }
    fn list(&self, config: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        if root == "a" || root.starts_with("a/") || root == "top/test_loose.py" {
            if self.2 { cjin_runner::request_stop(); }
            let (fault, cause) = ToolFault::no_temp_folder(Path::new("/tmp/x"), &std::io::Error::other("Not a directory"));
            return Err(if self.1 {
                let met = MetFault { fault, cause, met: Instant::now() };
                ListingError::Pending {
                    message: met.cause.clone(), fault: Some(met), stop: None,
                    tracer_fault: false,
                    tests: if self.3 { vec!["py:a/test_one.py::test_one".into()] } else { vec![] }, changed: None,
                }
            } else {
                ListingError::Fatal(fault.error(&cause))
            });
        }
        self.0.runner("pytest").list(config, root)
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.0.runner("pytest").run_file(cases)
    }
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.0.runner("pytest").stored_file_of(case)
    }
    fn chain(&self, case: &TestCase) -> Chain { self.0.runner("pytest").chain(case) }
}

fn no_temp_folder_listing((other_root, cargo_shaped, stop_before, stop_after, pending_tests, build_stop): (bool, bool, bool, bool, bool, bool)) {
    let mut repo = Repo::new();
    if stop_after {
        repo.stop_at_placement_told = true;
        repo.placement_error = Some(cjin_ting::TingError::Stopped(cjin_ting::StopKind::Told,
            "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.".into()));
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
    }
    if build_stop { repo.broken.push("1:py:b".into()); }
    repo.cargo_roots.clear();
    repo.roots = if other_root { vec!["a".into(), "b".into()] } else { vec!["a".into()] };
    repo.outcomes.retain(|id, _| id == "py:a/test_one.py::test_one" || other_root && id == "py:b/test_b.py::test_b");
    repo.with_world(|world| {
        let runners = Faulting(world.runners, cargo_shaped, stop_before, pending_tests);
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zut".into(), base: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove_on_clock(&world, &ask, &mut report, &|| Duration::from_secs(23));
        if build_stop {
            let text = report.text();
            let Err(RunFault::Failed(ending)) = result else { panic!("{result:?}: {text}") };
            assert!(ending.starts_with("1:") && ending.contains("b does not compile"), "{ending}: {text}");
            assert!(report.faults.iter().any(|fault| fault.reason == "no-temp-folder")
                || report.late_faults.iter().any(|fault| fault.fault.reason == "no-temp-folder"), "{ending}: {text}");
            let cause = "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory";
            assert_eq!(format!("{text}\n{ending}").matches(cause).count(), 1, "{ending}: {text}");
            return;
        }
        if stop_after {
            let text = report.text();
            let cause = "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory";
            let fault = "tool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write";
            let told = "Jin was told to stop; it ended 1 run and launched nothing more.";
            assert!(result.is_ok(), "{result:?}: {text}");
            assert_eq!(report.exit, 4, "{text}");
            assert_eq!(text.matches(cause).count(), 1, "{text}");
            assert_eq!(text.matches(told).count(), 1, "{text}");
            assert_eq!(text.lines().last(), Some(fault), "{text}");
            assert!(stand_ins::in_order(&text, &[told, fault]), "{text}");
            return;
        }
        if stop_before {
            let text = report.text();
            let cause = "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory";
            let fault = "tool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write";
            assert!(result.is_ok(), "{result:?}: {text}");
            assert_eq!(report.exit, 5, "{text}");
            assert_eq!(text.matches(cause).count(), 1, "{text}");
            let last = text.lines().last().unwrap_or("");
            assert!(last.starts_with("Jin was told to stop"), "{text}");
            assert_eq!(report.stop_line.as_deref(), Some(last), "{text}");
            assert!(stand_ins::in_order(&text, &[fault, last]), "{text}");
            return;
        }
        assert!(matches!(&result, Err(RunFault::Failed(_))), "result: {result:?}; faults: {:?}", report.faults);
        let Err(RunFault::Failed(text)) = result else { unreachable!() };
        assert_eq!(ToolFault::from_text(&text), Some(ToolFault::new("no-temp-folder", "The same command once the temporary folder is one Jin can write")));
        assert_eq!(ToolFault::cause(&text).as_deref(), Some("Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory"));
        assert!(report.faults.is_empty(), "{:?}", report.faults);
        assert!(report.late_faults.is_empty(), "{:?}", report.late_faults);
        assert!(!report.refusal.as_deref().is_some_and(|line| line.contains("scratch home")), "{:?}", report.refusal);
        assert!(!report.findings.iter().any(|line| line.contains("scratch home") || line.contains("a/test_one.py") && line.contains("dropped")), "{:?}", report.findings);
        assert!(!report.size.as_deref().is_some_and(|line| line.contains("its listing failed")), "{:?}", report.size);
        assert!(report.ran.is_empty());
        assert!(!report.pending.iter().any(|(case, _)| case.id == "py:a/test_one.py::test_one"));
        assert!(repo.started_cases.lock().unwrap().is_empty());
    });
}

#[test]
fn feedback_root_no_temp_folder_is_not_a_listing_failure() {
    let mut repo = Repo::new();
    repo.roots = vec!["b".into(), "top".into()];
    repo.cargo_roots.clear();
    repo.levels = Some(vec!["zut".into(), "zit".into()]);
    repo.undeclared.push("top/test_loose.py".into());
    repo.base.insert("top/test_loose.py".into(), "1".into());
    repo.edit("top/test_loose.py", "2");
    repo.edit("b/src.py", "2");
    repo.with_world(|world| {
        let runners = Faulting(world.runners, false, false, false);
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zut".into(), base: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove_on_clock(&world, &ask, &mut report, &|| Duration::from_secs(23));
        let text = report.text();
        let Err(RunFault::Failed(ending)) = result else { panic!("{result:?}: {text}") };
        let all = format!("{text}\n{ending}");
        assert!(!all.contains("could not be listed"), "{all}");
        assert!(!all.contains("its listing failed"), "{all}");
        assert!(!report.not_run.iter().any(|line| line.contains("could not be listed") || line.contains("listing failed")), "{all}");
        assert_eq!(all.matches("Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory").count(), 1, "{all}");
        assert_eq!(ToolFault::from_text(&ending), Some(ToolFault::new("no-temp-folder", "The same command once the temporary folder is one Jin can write")));
    });
}

macro_rules! no_temp_folder_rows {
    ($($name:ident: $other_root:expr),+ $(,)?) => {
        $(#[test] fn $name() {
            if (($other_root).2 || ($other_root).3) && !stand_ins::told_row_in_child(stringify!($name), stringify!($name)) { return; }
            no_temp_folder_listing($other_root);
        })+
    };
}

no_temp_folder_rows! {
    listing_alone: (false, false, false, false, false, false),
    other_root_has_a_test: (true, false, false, false, false, false),
    cargo_shaped_listing_alone: (false, true, false, false, false, false),
    told_stop_before_the_meeting: (false, false, true, false, false, false),
    told_stop_after_the_listing: (true, false, false, true, false, false),
    another_listing_stop_names_the_fault: (true, false, false, false, false, true),
    pending_listing_with_tests_drops_them: (false, true, false, false, true, false),
}
