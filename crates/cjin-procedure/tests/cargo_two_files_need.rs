// codechi:test zit
mod stand_ins;

use cjin_procedure::{prove, Ask};
use cjin_report::Report;
use cjin_store::{FileTime, Observations, SavedRun};
use stand_ins::Repo;
use std::sync::Mutex;
use std::time::Duration;

#[test]
fn later_cargo_launch_fits_each_runner_file() {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into()];
    repo.cargo_roots = vec!["b".into()];
    repo.outcomes.retain(|test, _| test == "py:a/test_one.py::test_one");
    for (test, file) in [
        ("rs:b/test/suite::one", "b/tests/one.rs"),
        ("rs:b/test/suite::two", "b/tests/two.rs"),
    ] {
        repo.declared.push((file.into(), "zut".into()));
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.inline.insert(test.into(), file.into());
        repo.outcomes.insert(test.into(), "pass".into());
        repo.reads.insert(test.into(), vec!["b/src.py".into()]);
        repo.store.save_run(&SavedRun {
            test, key: "stored", rows: &[], duration_ms: Some(10), platform: "test", outcome: "pass",
            reason: None, output: "", caller: "prove", group: None,
        }, &[]).unwrap();
    }
    let (report, result) = repo.with_fits(|need| need <= Duration::from_millis(10), |world| {
        let ask = Ask {
            level: "zut".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(),
            full: true, because: "asked".into(), jobs: 1, ..Ask::default()
        };
        let mut report = Report::default();
        let (_, result) = prove(world, &repo.store, None, &ask, &mut report);
        (report, result)
    });
    let text = report.text();
    assert!(report.ran.iter().any(|run| run.case.id == "py:a/test_one.py::test_one"), "{text}");
    for test in ["rs:b/test/suite::one", "rs:b/test/suite::two"] {
        assert!(report.ran.iter().any(|run| run.case.id == test), "{test}: {text}");
        assert!(!report.pending.iter().any(|(case, _)| case.id == test), "{test}: {text}");
    }
    assert!(result.is_ok(), "{result:?}: {text}");
}

fn file_estimate(source: &str, file: &str, cases: &[(&str, Option<i64>)], file_ms: Option<i64>, need_ms: u64, size: &str) {
    let mut repo = Repo::new();
    repo.roots = vec!["b".into()];
    repo.cargo_roots = vec!["b".into()];
    repo.outcomes.clear();
    repo.declared.push((file.into(), "zut".into()));
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    let file_times: Vec<_> = file_ms.into_iter().map(|duration_ms| FileTime { source, file, duration_ms }).collect();
    for (test, duration_ms) in cases {
        repo.inline.insert((*test).into(), file.into());
        repo.outcomes.insert((*test).into(), "pass".into());
        repo.store.save_run(&SavedRun {
            test, key: "stored", rows: &[cjin_rows::Row::new(cjin_rows::CLAIM, file, "stale")],
            duration_ms: *duration_ms, platform: "test", outcome: "pass",
            reason: None, output: "", caller: "prove", group: None,
        }, &file_times).unwrap();
    }
    let needs = Mutex::new(Vec::new());
    let (report, result) = repo.with_fits(|need| {
        needs.lock().unwrap().push(need);
        true
    }, |world| {
        let ask = Ask {
            level: "zut".into(), zone: Some("b".into()), base: "HEAD".into(), commit: "HEAD".into(),
            full: true, because: "asked".into(), jobs: 1, ..Ask::default()
        };
        let mut report = Report::default();
        let (_, result) = prove(world, &repo.store, None, &ask, &mut report);
        (report, result)
    });
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    for (test, _) in cases {
        assert!(report.ran.iter().any(|run| run.case.id == *test), "{test}: {text}");
    }
    let needs = needs.into_inner().unwrap();
    assert!(needs.contains(&Duration::from_millis(need_ms)), "{needs:?}: {text}");
    assert!(report.size.as_deref().unwrap_or_default().contains(size), "{text}");
}

macro_rules! estimate_case {
    ($name:ident, $source:expr, $file:expr, $cases:expr, $file_ms:expr, $need:expr, $size:expr) => {
        #[test]
        fn $name() {
            file_estimate($source, $file, $cases, $file_ms, $need, $size);
        }
    };
}

estimate_case!(file_estimate_grouped_cargo_time_once, "rs:b", "b/tests/suite.rs",
    &[("rs:b/test/suite::one", None), ("rs:b/test/suite::two", None)], Some(5000), 5000, "about 5 s");
estimate_case!(file_estimate_pytest_members_and_overhead_once, "py:b", "b/test_estimate.py",
    &[("py:b/test_estimate.py::test_one", Some(2000)), ("py:b/test_estimate.py::test_two", Some(3000))],
    Some(4000), 9000, "about 9 s");
estimate_case!(file_estimate_measured_single, "py:b", "b/test_estimate.py",
    &[("py:b/test_estimate.py::test_one", Some(2000))], None, 2000, "about 2 s");
estimate_case!(file_estimate_unmeasured_member_adds_nothing, "py:b", "b/test_estimate.py",
    &[("py:b/test_estimate.py::test_one", Some(2000)), ("py:b/test_estimate.py::test_two", None)],
    Some(4000), 6000, "about 6 s");
