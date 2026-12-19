// codechi:test zut
use crate::RunError;

#[test]
fn a_bound_or_stop_leaves_the_run_bounded() {
    let stop = crate::told_to_stop("x");
    let bound = "x was stopped at the bound --within gave this invocation";
    let deadline = "4:x was stopped at the 5 s deadline, with every process it started.";
    for (text, expected) in [
        (bound, RunError::Bounded { message: bound.into(), kept: vec![] }),
        (stop.as_str(), RunError::Bounded { message: stop.clone(), kept: vec![] }),
        (deadline, RunError::Fatal(deadline.into())),
        ("build failed", RunError::Fatal("build failed".into())),
    ] {
        assert_eq!(RunError::from(text.to_owned()), expected, "{text}");
    }
}
