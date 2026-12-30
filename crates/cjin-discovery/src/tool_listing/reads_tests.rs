use super::list_tests::{listed, Stub};
use cjin_rows::{Row, WT};
use cjin_runner::ListingError;

#[test]
fn a_failed_listing_keeps_the_reads_of_its_failure() {
    let reads = vec![Row::new(WT, "a/broken.py", "v2")];
    let (made, listed) = listed(&Stub(Err(ListingError::Failed { message: "1:failed".into(), reads: reads.clone() })));
    assert_eq!(made.reads(&listed), reads);
}
