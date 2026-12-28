// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, DefaultBase, Runners, World};
use cjin_report::Report;
use cjin_runner::{Chain, Discovery, ListingError, RunError, RunFault, Runner, StopKind, TestRun};
use cjin_store::{History, Paths};
use cjin_ting::{Passage, Reach, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use stand_ins::{in_order, Repo};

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
        Err(if self.told {
            cjin_runner::request_stop();
            cjin_runner::note_run_end();
            RunFault::Stopped(StopKind::Ended, cjin_runner::told_to_stop("py:b listing"))
        } else {
            cjin_runner::bound_invocation(std::time::Instant::now());
            RunFault::Stopped(StopKind::Bound, "py:b listing was stopped at the bound --within gave this invocation".into())
        }.into())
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

struct CutTing<'a> {
    inner: &'a dyn Ting,
    stopped: &'a AtomicBool,
}

impl Ting for CutTing<'_> {
    fn test_files(&self, left_out: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> {
        self.inner.test_files(left_out)
    }

    fn reach(&self, changed: &[String]) -> Result<Reach, TingError> {
        if self.stopped.load(Ordering::SeqCst) {
            return Err(stand_ins::ting_cut());
        }
        self.inner.reach(changed)
    }

    fn passage(&self, test: &str, paths: &[String]) -> Result<Passage, TingError> {
        self.inner.passage(test, paths)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Case { Listed, Kept, Stored, CutPickedId, CutReach }

fn stopped_listing_keeps_previously_listed_picks(told: bool, case: Case) {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "b".into()];
    repo.cargo_roots.clear();
    repo.listing_rows = case == Case::Kept;
    repo.outcomes.retain(|id, _| id == "py:a/test_one.py::test_one" || id == "py:a/test_three.py::test_three"
        || case == Case::CutPickedId && id == "py:b/test_b.py::test_b");
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    if case == Case::CutReach {
        repo.edit("a/extra.py", "2");
    }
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
        let cut = CutTing { inner: world.ting, stopped: &runners.stopped };
        let ting: &dyn Ting = if case == Case::CutReach { &cut } else { world.ting };
        let world = World { runners: &runners, ting, ready: &fits, fits: &fits, ..*world };
        let ask = Ask { level: "zut".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(), include_ignored: false,
            plan: false, full: case != Case::CutPickedId, because: "asked".into(), jobs: 1, default_base: DefaultBase::None };
        let mut report = Report::default();
        let (proved, result) = cjin_procedure::prove(&world, &ask, &mut report);
        let stop = result.err().into_iter().map(|fault| fault.message().to_owned()).chain(report.findings.iter().cloned()).collect::<Vec<_>>().join("\n");
        if told {
            let stopped = stop.lines().find(|line| line.contains("because Jin was told to stop")).unwrap();
            assert!(stopped.contains("py:b"), "{stopped}");
            assert!(!stopped.contains("py:a"), "{stopped}");
        } else if case != Case::CutReach {
            let text = report.text();
            assert!(!text.contains("root was listed:"), "{text}");
            let bound = text.lines().find(|line| line.contains("roots not listed: ")).unwrap_or_else(|| panic!("{text}"));
            let roots = bound.split_once("roots not listed: ").unwrap().1;
            assert_eq!(roots.split([';', '.']).next(), Some("py:b"), "{text}");
            assert_eq!(text.matches("roots not listed").count(), 1, "{text}");
            assert_eq!(report.stop_kind, BTreeSet::from([cjin_report::StopKind::Bound]), "{text}");
            assert_eq!(report.stop_line.as_deref(), Some(bound), "{text}");
            assert_eq!(text.lines().last(), Some(bound), "{text}");
            assert!(bound.contains("py:b listing was stopped at the bound"), "{text}");
        }
        assert_eq!(*repo.listed.lock().unwrap(), ["py:a"]);
        assert_eq!(proved.listings_saved, 1);
        if case == Case::Kept {
            let now = |row: &cjin_rows::Row| cjin_rows::RowSource::current(world.rows, row);
            let kept = cjin_discovery::matching_inventory(world.store, "py:a", &now).unwrap().unwrap_or_else(|| panic!("py:a would be listed again"));
            let mut tests = kept.tests;
            tests.sort_unstable();
            assert_eq!(tests, ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]);
        }
        if case == Case::CutReach {
            let text = report.text();
            let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said index.state indexing.", world.top.display());
            assert_eq!(text.matches(&wait).count(), usize::from(!told), "{text}");
            let kinds = if told { vec![cjin_report::StopKind::Told, cjin_report::StopKind::Bound] } else { vec![cjin_report::StopKind::Bound] };
            assert_eq!(report.stop_kind, BTreeSet::from_iter(kinds), "{text}");
            let order = if told {
                ["finding: py:b listing was stopped, with every process it started", "\nJin was told to stop; "]
            } else {
                [wait.as_str(), "\nthe bound passed"]
            };
            assert!(in_order(&text, &order), "{text}");
            let last = text.lines().last().unwrap();
            assert_eq!(report.stop_line.as_deref(), Some(last), "{text}");
            if !told {
                let roots = last.split_once("roots not listed: ").unwrap_or_else(|| panic!("{text}")).1;
                assert_eq!(roots.split([';', '.']).next(), Some("py:b"), "{text}");
            }
            if told {
                assert!(last.starts_with("Jin was told to stop; it ended ") && last.ends_with("launched nothing more."), "{text}");
                assert!(!last.contains("py:b listing was stopped"), "{text}");
            } else {
                assert!(last.contains("py:b listing was stopped at the bound"), "{text}");
            }
        }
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
    if case == Case::Kept {
        let findings = repo.store.findings().unwrap();
        assert!(findings.iter().any(|(kind, message)| kind == "listing" && message.starts_with("py:a\t")), "{findings:?}");
        assert!(!findings.iter().any(|(kind, message)| kind == "listing" && message.starts_with("py:b\t")), "{findings:?}");
    }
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
    told_keeps_first_listing: true => Case::Kept,
    bound_keeps_first_listing: false => Case::Kept,
    bound_keeps_stored_answer: false => Case::Stored,
    told_keeps_stored_answer: true => Case::Stored,
    bound_does_not_drop_cut_root_pick: false => Case::CutPickedId,
    told_does_not_drop_cut_root_pick: true => Case::CutPickedId,
    bound_listing_stop_outlives_a_cut_reach: false => Case::CutReach,
    told_listing_stop_outlives_a_cut_reach: true => Case::CutReach,
}
