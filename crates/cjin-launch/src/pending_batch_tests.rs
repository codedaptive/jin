// codechi:test zut
use super::pending_batch;
use cjin_runner::{Ending, RunError};

#[test]
fn pending_batch_keeps_the_no_result_shape_of_an_error_with_nothing_kept() {
    let error = RunError::from(Ending::LeftOut("src/hidden.rs".into(), std::time::Instant::now()));
    assert_eq!(pending_batch(1, 2, error.clone()), vec![(1, Some(Err(error.clone()))), (2, Some(Err(error)))]);
}
