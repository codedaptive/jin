// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, DefaultBase, Runners, World};
use cjin_report::Report;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use cjin_store::Paths;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use stand_ins::Repo;

struct Interrupted<'a> {
    inner: &'a dyn Runners,
    stopped: AtomicBool,
    told: bool,
}

impl Runners for Interrupted<'_> {
    fn runner(&self, _: &str) -> &dyn Runner { self }
}

impl Runner for Interrupted<'_> {
    fn list(&self, config: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        if root != "b" {
            return self.inner.runner(&config.kind).list(config, root);
        }
        self.stopped.store(true, Ordering::SeqCst);
        let message = if self.told {
            cjin_runner::request_stop();
            cjin_runner::told_to_stop("py:b listing")
        } else {
            cjin_runner::bound_invocation(std::time::Instant::now());
            "py:b listing was stopped at the bound --within gave this invocation".into()
        };
        Err(ListingError::Pending { message, tracer_fault: false, tests: vec![] })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.runner("pytest").stored_file_of(case)
    }
    fn chain(&self, case: &TestCase) -> Chain { self.inner.runner("pytest").chain(case) }

    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> {
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Case { Listed, Stored, CutPickedId }

fn stopped_listing_keeps_previously_listed_picks(told: bool, case: Case) {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "b".into()];
    repo.cargo_roots.clear();
    repo.outcomes.retain(|id, _| id == "py:a/test_one.py::test_one" || id == "py:a/test_three.py::test_three"
        || case == Case::CutPickedId && id == "py:b/test_b.py::test_b");
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    if case == Case::Stored {
        repo.budget = Some(1);
        let (seed, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert_eq!(seed.ran.iter().map(|run| run.case.id.as_str()).collect::<Vec<_>>(), ["py:a/test_one.py::test_one"]);
        assert_eq!(seed.pending.iter().map(|(test, _)| test.id.as_str()).collect::<Vec<_>>(), ["py:a/test_three.py::test_three"]);
        repo.budget = None;
        repo.listed.lock().unwrap().clear();
    }
    if case == Case::CutPickedId {
        repo.reaches.remove("b/src.py");
        let (seed, result) = repo.prove("zut", Some("b"), false, true);
        result.unwrap();
        assert_eq!(seed.ran.iter().map(|run| run.case.id.as_str()).collect::<Vec<_>>(), ["py:b/test_b.py::test_b"]);
        assert!(repo.store.readers("wt", "b/src.py").unwrap().iter().any(|(id, _)| id == "py:b/test_b.py::test_b"));
        repo.edit("b/src.py", "3");
        repo.listed.lock().unwrap().clear();
    }
    repo.with_world(|world| {
        let runners = Interrupted { inner: world.runners, stopped: AtomicBool::new(false), told };
        let fits = |_: std::time::Duration| !runners.stopped.load(Ordering::SeqCst);
        let world = World { runners: &runners, ready: &fits, fits: &fits, ..*world };
        let ask = Ask { level: "zut".into(), zone: None, base: "HEAD".into(), include_ignored: false,
            plan: false, full: case != Case::CutPickedId, because: "asked".into(), jobs: 1, default_base: DefaultBase::None };
        let mut report = Report::default();
        let (proved, result) = cjin_procedure::prove(&world, &ask, &mut report);
        let stop = result.err().into_iter().chain(report.findings.iter().cloned()).collect::<Vec<_>>().join("\n");
        assert!(stop.contains("py:b"), "{stop}");
        if told {
            let stopped = stop.lines().find(|line| line.contains("because Jin was told to stop")).unwrap();
            assert!(stopped.contains("py:b"), "{stopped}");
            assert!(!stopped.contains("py:a"), "{stopped}");
        } else {
            let unlisted = stop.lines().find(|line| line.contains("root was listed:")).unwrap();
            assert!(unlisted.contains("py:b"), "{unlisted}");
            assert!(!unlisted.contains("py:a"), "{unlisted}");
        }
        assert_eq!(*repo.listed.lock().unwrap(), ["py:a"]);
        assert_eq!(proved.listings_saved, 1);
        if case == Case::CutPickedId {
            assert!(!report.findings.iter().any(|line| line.contains("no listing names it now")), "{}", report.text());
            return;
        }
        if case == Case::Stored {
            assert_eq!(report.answered.iter().map(|(test, _)| test.id.as_str()).collect::<Vec<_>>(),
                ["py:a/test_one.py::test_one"], "{}", report.text());
        }
        let mut pending: Vec<_> = report.pending.iter().map(|(case, _)| case.id.as_str()).collect();
        pending.sort_unstable();
        if case == Case::Stored {
            assert_eq!(pending, ["py:a/test_three.py::test_three"], "{}", report.text());
            assert_eq!(report.remaining, 1, "{}", report.text());
        } else {
            assert_eq!(pending, ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"], "{}", report.text());
            assert_eq!(report.remaining, 2, "{}", report.text());
        }
    });
}

macro_rules! stopped_cases {
    (@case) => { Case::Listed };
    (@case $case:expr) => { $case };
    ($($name:ident: $told:expr $(=> $case:expr)?),+ $(,)?) => {
        $(#[test]
        fn $name() {
            if std::env::var_os("CJIN_LISTING_STOP_CHILD").is_some() {
                stopped_listing_keeps_previously_listed_picks($told, stopped_cases!(@case $($case)?));
                return;
            }
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", stringify!($name), "--nocapture"])
                .env("CJIN_LISTING_STOP_CHILD", "1")
                .output().unwrap();
            assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        })+
    };
}

stopped_cases! {
    bound_after_first_listing: false,
    told_after_first_listing: true,
    bound_keeps_stored_answer: false => Case::Stored,
    told_keeps_stored_answer: true => Case::Stored,
    bound_does_not_drop_cut_root_pick: false => Case::CutPickedId,
    told_does_not_drop_cut_root_pick: true => Case::CutPickedId,
}
