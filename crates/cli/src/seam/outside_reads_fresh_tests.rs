use super::outside_reads::OutsideReads;
use crate::integration::scratch_repo::Scratch;
use crate::record::adhoc_check;
use checks::Check;

#[test]
fn fresh_reads_now_and_leaves_no_old_read_kept() {
    let dir = Scratch::new();
    dir.write("dep.txt", "one\n");
    let check = Check { outside: vec!["dep.txt".to_string()], ..adhoc_check(&["true".to_string()]) };
    let mut reads = OutsideReads::default();
    let before = reads.kept(&check, &dir.0).unwrap();
    dir.write("dep.txt", "changed\n");
    // A reader that has never kept anything reads the file as it is now.
    let now = OutsideReads::default().fresh(&check, &dir.0).unwrap();
    assert_ne!(before, now, "the file's change shows in a read made now");
    assert_eq!(reads.fresh(&check, &dir.0).unwrap(), now, "fresh() reads the file as it is now");
    dir.write("dep.txt", "again\n");
    let later = OutsideReads::default().fresh(&check, &dir.0).unwrap();
    assert_ne!(now, later, "the second change shows in a read made now");
    assert_eq!(reads.kept(&check, &dir.0).unwrap(), later, "fresh() keeps neither an old read nor its own");
}
