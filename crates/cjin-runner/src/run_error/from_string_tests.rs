// codechi:test zut
use crate::RunError;

#[test]
fn a_bound_or_stop_leaves_the_run_bounded() {
    let stop = crate::told_to_stop("x");
    let failed = "1:x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let bound = "x was stopped at the bound --within gave this invocation";
    let deadline = "4:x was stopped at the 5 s deadline, with every process it started.";
    for (text, expected) in [
        (bound, RunError::Bounded { message: bound.into(), kept: vec![], fault: None }),
        (stop.as_str(), RunError::Bounded { message: stop.clone(), kept: vec![], fault: None }),
        (deadline, RunError::Fatal(deadline.into())),
        ("build failed", RunError::Fatal("build failed".into())),
        ("1:the Swift build of the tests of app failed: error: x", RunError::Fatal("1:the Swift build of the tests of app failed: error: x".into())),
        ("1:x was stopped at the bound --within gave this invocation", RunError::Fatal("1:x was stopped at the bound --within gave this invocation".into())),
        (failed, RunError::Fatal(failed.into())),
    ] {
        assert_eq!(RunError::from(text.to_owned()), expected, "{text}");
    }
}
