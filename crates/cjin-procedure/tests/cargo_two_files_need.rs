// codechi:test zit
mod stand_ins;

use cjin_procedure::{prove, Ask, World};
use cjin_report::Report;
use cjin_store::{Observations, SavedRun};
use stand_ins::Repo;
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
            test, key: "stored", rows: &[], duration_ms: 10, platform: "test", outcome: "pass",
            reason: None, output: "", caller: "prove", group: None,
        }).unwrap();
    }
    let (report, result) = repo.with_world(|world| {
        let fits = |need| need <= Duration::from_millis(10);
        let world = World { ready: &fits, fits: &fits, ..*world };
        let ask = Ask {
            level: "zut".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(),
            full: true, because: "asked".into(), jobs: 1, ..Ask::default()
        };
        let mut report = Report::default();
        let (_, result) = prove(&world, &ask, &mut report);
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
