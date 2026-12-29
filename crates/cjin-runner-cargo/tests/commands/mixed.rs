use super::command_fixture::{fixture_top, report, run_fixture, settled};
use cjin_runner::{Ending, RunError, Runner, TestRun};
use cjin_rows::WT;

pub(super) fn covers_hidden(run: &TestRun) {
    assert!(run.group.iter().any(|(_, _, members)| members.iter().any(|r| r.kind == WT && r.name == "hidden")), "{run:?}");
}
pub(super) fn mixed(bounded: bool) {
    run_fixture(|runner, case, first, _| {
        std::fs::write(fixture_top().join("hidden"), "unread").unwrap();
        std::fs::remove_file(first.join("debug/the-program.d")).unwrap();
        settled();
        let mut two = case.clone();
        two.id = "r:a/test/suite::two".into();
        let cjin_cases::TestKind::Cargo { name, .. } = &mut two.kind else { panic!() };
        *name = "two".into();
        match (bounded, runner.run_file(&[case, &two])) {
            (true, Err(RunError { ending: Ending::Bounded { .. }, kept, .. })) => {
                assert_eq!(kept.iter().map(|run| run.as_ref().map(|run| run.outcome.as_str())).collect::<Vec<_>>(),
                    [Some("fail"), None]);
                covers_hidden(kept[0].as_ref().unwrap());
            },
            (false, Ok(runs)) => {
                assert_eq!(runs.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), ["fail", "pass"]);
                for run in &runs {
                    assert_eq!(run.reason, Some(cjin_rows::Reason::Reported));
                    covers_hidden(run);
                }
            },
            other => panic!("{other:?}"),
        }
        let notes = runner.notes();
        assert!(notes.iter().any(|m| m.contains("the-program") && m.contains("inputs not known")
            && m.contains("r:a/test/suite::one") && m.contains("r:a/test/suite::two")), "{notes:?}");
    }, |a, _, _, _, [build, _]| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(101);
        run.output = "test one ... FAILED\ntest two ... ok\ntest result: FAILED. 1 passed; 1 failed".into();
        vec![run, cjin_tracer::Traced { over_limit: bounded, ..build.clone() }]
    });
}
