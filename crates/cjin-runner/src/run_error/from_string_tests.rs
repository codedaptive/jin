// codechi:test zut
use crate::RunError;

#[test]
fn the_bound_or_a_stop_leaves_the_run_bounded() {
    let bound = "x was stopped at the bound --within gave this invocation";
    let deadline = "4:x was stopped at the 5 s deadline, with every process it started.";
    let told = crate::told_to_stop("x");
    for (text, expected) in [
        (told.as_str(), RunError::Bounded { message: told.clone(), kept: vec![] }),
        (bound, RunError::Bounded { message: bound.into(), kept: vec![] }),
        (deadline, RunError::Fatal(deadline.into())),
        ("build failed", RunError::Fatal("build failed".into())),
    ] {
        assert_eq!(RunError::from(text.to_owned()), expected, "{text}");
    }
}
