use crate::BuildRecords;

#[test]
fn empty_by_default() {
    assert_eq!(BuildRecords::default(), BuildRecords { reads: vec![], writes: vec![] });
}
