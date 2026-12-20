// codechi:test zut
use super::super::KeptReads;
use cjin_rows::Row;

#[test]
fn deref() {
    let rows = vec![Row::new("wt", "src/lib.rs", "a"), Row::new("out", "/x", "b")];
    let kept = KeptReads::new(rows.clone());
    assert_eq!(&*kept, &[Row::new("wt", "src/lib.rs", "a"), Row::new("out", "/x", "b")][..]);
    assert_eq!(KeptReads::new(Vec::new()).len(), 0);
}
