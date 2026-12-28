// codechi:test zit
use super::{artifacts::run_fixture, *};
use cjin_cases::{TestKind, ToolFault};
use cjin_runner::{Ending, RunError};
use cjin_tracer::Traced;

fn build_output_missing(recorded: bool) {
    run_fixture(|runner, case, first, _| {
        let harness = first.join("debug/suite-a");
        if recorded {
            fs::remove_file(&harness).unwrap();
        } else {
            fs::write(&harness, "built").unwrap();
        }
        command_fixture::settled();
        let result = runner.run(case);
        assert!(matches!(&result, Err(RunError { ending: Ending::Pending { fault: Some(_), tracer_fault: false, retry_on_change: None, .. }, .. })), "{result:?}");
        let Err(RunError { ending: Ending::Pending { fault: Some(fault), .. }, .. }) = result else { unreachable!() };
        assert_eq!(ToolFault::from_text(&fault), Some(ToolFault::new("build-output-missing", "the same command, which builds it again")));
        assert_eq!(fault.lines().last(), Some("tool fault: build-output-missing; slower path: the same command, which builds it again"));
        assert!(fault.contains(harness.to_str().unwrap()), "{fault}");
        assert!(fault.contains(first.to_str().unwrap()), "{fault}");

        let mut other = case.clone();
        other.id = "r:b/test/suite::one".into();
        let TestKind::Cargo { root, .. } = &mut other.kind else { panic!() };
        *root = "b".into();
        assert_eq!(runner.run(&other).unwrap().outcome, "pass");
    }, |first, _, _, _, _| {
        if !recorded { fs::remove_file(first.join("debug/suite-a")).unwrap(); }
        vec![Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed".into(), ..Default::default() }]
    });
}

macro_rules! build_output_missing_cases {
    ($( $name:ident: $recorded:expr ),+ $(,)?) => {
        $(#[test] fn $name() { build_output_missing($recorded); })+
    };
}

build_output_missing_cases! {
    build_output_missing_not_recorded: false,
    build_output_missing_removed_after_build: true,
}
