use std::io;

use crate::store::PublishError;

use super::RunError;

#[test]
fn an_io_error_keeps_its_message() {
    let error = RunError::from(io::Error::other("disk full"));
    assert_eq!(error, RunError::Io("disk full".into()));
    assert_eq!(error.to_string(), "cannot use the store: disk full");
}

#[test]
fn a_publish_error_is_kept_whole() {
    let error = RunError::from(PublishError::Io("disk full".into()));
    assert_eq!(error, RunError::Publish(PublishError::Io("disk full".into())));
    assert_eq!(error.to_string(), "cannot write the receipt: disk full");
}

#[test]
fn a_run_error_says_the_run_did_not_finish() {
    assert_eq!(RunError::Run("killed".into()).to_string(), "the run did not finish: killed");
}

#[test]
fn a_nested_run_keeps_the_holder_and_instructions() {
    let error = RunError::from(io::Error::other(crate::lock::NestedRun {
        holder: 4242,
        lock: ".jin/locks/unit".into(),
    }));
    assert_eq!(error, RunError::Nested { holder: 4242, lock: ".jin/locks/unit".into() });
    assert_eq!(error.to_string(), "started inside the ccjin run with pid 4242, which holds the lock .jin/locks/unit, in the same folder: run the inner command directly or in another checkout");
}
