use cjin_rows::*;
#[test]
fn identity_includes_kind_name_and_hash() {
    let row = Row::new(WT, "p", "v");
    assert_eq!((&*row.kind, &*row.name, &*row.hash), ("wt", "p", "v"));
    assert_ne!(row, Row::new(STAT, "p", "v"));
    assert_ne!(row, Row::new(WT, "p", "other"));
    assert_ne!(row, Row::new(WT, "q", "v"));
}
