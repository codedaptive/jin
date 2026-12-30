use super::list_tests::{listed, Stub};
use cjin_rows::{Row, WT};
use cjin_runner::ListingError;

#[test]
fn a_listing_whose_files_cannot_be_named_keeps_its_rows_as_reads() {
    let (made, listed) = listed(&Stub(Ok("rs:not-this-runner")));
    assert!(matches!(listed.as_ref().map_err(|error| &**error), Err(ListingError::Fatal(_))));
    assert_eq!(made.reads(&listed), [Row::new(WT, "a/input", "v1")]);
    assert!(made.test_files.is_empty());
}
