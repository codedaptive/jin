// codechi:test zut
use crate::RunError;

#[test]
fn only_the_bound_leaves_the_run_bounded() {
    let bound = "x was stopped at the bound --within gave this invocation";
    let deadline = "4:x was stopped at the 5 s deadline, with every process it started.";
    for (text, expected) in [
        (bound, RunError::Bounded { message: bound.into(), kept: vec![] }),
        (deadline, RunError::Fatal(deadline.into())),
        ("build failed", RunError::Fatal("build failed".into())),
        ("1:the Swift build of the tests of app failed: error: x", RunError::Fatal("1:the Swift build of the tests of app failed: error: x".into())),
        ("1:x was stopped at the bound --within gave this invocation", RunError::Fatal("1:x was stopped at the bound --within gave this invocation".into())),
    ] {
        assert_eq!(RunError::from(text.to_owned()), expected, "{text}");
    }
}
