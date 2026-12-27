// codechi:test rit
use super::command_fixture::{report, run_fixture};
use cjin_rows::Reason;
use cjin_runner::{Ending, RunError, Runner};
use cjin_store::BuildReads;

#[test]
fn a_forged_failure_is_left_for_the_single_run() {
    run_fixture(|runner, one, _, _| {
        let mut two = one.clone();
        two.id = "r:a/test/suite::two".into();
        let cjin_cases::TestKind::Cargo { name, .. } = &mut two.kind else { panic!() };
        *name = "two".into();
        let result = runner.run_file(&[one, &two]);
        assert!(matches!(result, Err(RunError { ending: Ending::Unknown { reason: Reason::Unclear, .. }, .. })), "{result:?}");
    }, |a, _, store, _, _| {
        store.learn_program("r:a/test/suite::one", "a/bin/the-program").unwrap();
        vec![cjin_tracer::Traced {
            code: Some(0),
            output: "running 2 tests\ntest one ... helper\nFAILED\nok\ntest two ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored\n".into(),
            ..report(&a.join("debug/the-program"))
        }]
    });
}
