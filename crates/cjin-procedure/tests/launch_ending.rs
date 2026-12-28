// codechi:test zit
mod stand_ins;

use cjin_cases::ToolFault;
use cjin_runner::{Ending, RunError, RunFault};
use stand_ins::{id, Repo};

#[test]
fn failed_build_ends_only_its_pytest_root_in_a_batch() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.default_zones.clear();
    repo.zones.push(("both".into(), vec!["a".into(), "b".into()]));
    let first = id("a/test_one.py");
    let second = id("b/test_b.py");
    repo.outcomes.retain(|test, _| test == &first || test == &second);
    repo.errors.insert(first.clone(), RunError::from(Ending::Fatal("1:a build failed".into())));

    let (report, result) = repo.prove("zut", Some("both"), false, true);
    let text = report.text();
    assert_eq!(*repo.started_cases.lock().unwrap(), [first, second.clone()], "{result:?}: {text}");
    assert!(report.ran.iter().any(|run| run.case.id == second && run.outcome == "pass"), "{text}");
}

macro_rules! cross_zone_ending_rows {
    ($($name:ident: $ending:expr, $continues:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into(), "b".into()];
            repo.default_zones.clear();
            repo.zones = vec![("za".into(), vec!["a".into()]), ("zb".into(), vec!["b".into()])];
            let first = id("a/test_one.py");
            let second = if $continues { id("b/test_b.py") } else { "rs:b/test/suite::works".into() };
            repo.outcomes.retain(|test, _| test == &first || test == &second);
            if !$continues {
                repo.cargo_roots = vec!["b".into()];
                repo.outcomes.insert(second.clone(), "pass".into());
                repo.inline.insert(second.clone(), "b/tests/suite.rs".into());
                repo.declared.push(("b/tests/suite.rs".into(), "zut".into()));
                repo.states.insert("b/tests/suite.rs".into(), "1".into());
                repo.base.insert("b/tests/suite.rs".into(), "1".into());
            }
            repo.errors.insert(first.clone(), RunError::from(Ending::Fatal($ending)));

            let (report, result) = repo.prove("zut", None, false, true);
            let text = report.text();
            let started = repo.started_cases.lock().unwrap();
            assert!(started.contains(&first), "{result:?}: {text}");
            assert_eq!(started.contains(&second), $continues, "{result:?}: {text}");
            if $continues {
                assert_eq!(result, Ok(()), "{text}");
                assert_eq!(report.exit, 1, "{result:?}: {text}");
                assert!(report.ran.iter().any(|run| run.case.id == second && run.outcome == "pass"), "{text}");
                assert_eq!(report.stop_line.as_deref(), Some("a build failed"), "{text}");
                assert!(!report.stop_kind.is_empty(), "{text}");
            } else {
                let Err(RunFault::Failed(line)) = &result else { panic!("expected store fault: {result:?}: {text}") };
                assert_eq!(ToolFault::from_text(line).map(|fault| fault.reason), Some("store-not-ready".into()), "{text}");
            }
        })+
    };
}

cross_zone_ending_rows! {
    store_not_ready_fatal_ends_every_launch:
        ToolFault::store_not_ready().error("store unusable for this call: disk I/O error"), false,
    failed_build_in_one_zone_lets_other_zones_launch: "1:a build failed".into(), true,
}

macro_rules! runner_fault_rows {
    ($($name:ident: $error:expr, $reason:literal, $finding:literal, $outcome:literal, $exit:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.roots = vec!["a".into(), "b".into()];
            repo.cargo_roots = vec!["b".into()];
            let first = id("a/test_one.py");
            let later = id("b/test_b.py");
            let cargo = "rs:b/test/suite::works";
            let file = "b/tests/suite.rs";
            repo.outcomes.retain(|test, _| test == &first || test == &later);
            repo.outcomes.insert(cargo.into(), $outcome.into());
            repo.inline.insert(cargo.into(), file.into());
            repo.declared.push((file.into(), "zut".into()));
            repo.states.insert(file.into(), "1".into());
            repo.base.insert(file.into(), "1".into());
            repo.errors.insert(first.clone(), RunError::from(Ending::Fatal($error)));

            let (report, result) = repo.prove("zut", None, false, true);
            let text = report.text();
            let started = repo.started_cases.lock().unwrap();
            assert!(started.contains(&first), "{result:?}: {text}");
            assert!(!started.contains(&later), "{result:?}: {text}");
            assert!(report.pending.iter().any(|(case, _)| case.id == later), "{result:?}: {text}");
            assert!(started.iter().any(|test| test == cargo), "{result:?}: {text}");
            assert!(report.ran.iter().any(|run| run.case.id == cargo && run.outcome == $outcome), "{result:?}: {text}");
            assert_eq!(report.faults.len(), 1, "{text}");
            assert_eq!(report.faults.iter().filter(|fault| fault.reason == $reason).count(), 1, "{text}");
            assert!(report.findings.iter().any(|finding| finding.contains($finding)), "{text}");
            assert_eq!(report.exit, $exit, "{result:?}: {text}");
        })+
    };
}

runner_fault_rows! {
    runner_fault_leaves_later_runner_pending_and_other_runner_passes:
        ToolFault::new("tool-missing", "install pytest").error("pytest is missing"), "tool-missing", "pytest is missing", "pass", 4,
    runner_fault_is_outranked_by_later_other_runner_failure:
        ToolFault::new("tool-missing", "install pytest").error("pytest is missing"), "tool-missing", "pytest is missing", "fail", 1,
    unstructured_runner_fault_leaves_later_runner_pending_and_other_runner_passes:
        "4:pytest failed to start".into(), "internal", "pytest failed to start", "pass", 4,
}
