use crate::claimed::recorded;
use cjin_rows::{Row, CLAIM, NODE, STAT, WT};

#[test]
fn recorded_matches_claims_by_kind_name_and_hash() {
    let file = Row::new(CLAIM, "Cargo.toml", "now");
    let node = Row::new(NODE, "zone:core", "code");
    for (claim, rows, expected) in [
        (&file, vec![file.clone()], true),
        (&file, vec![Row::new(WT, "Cargo.toml", "now")], true),
        (&file, vec![Row::new(CLAIM, "Cargo.toml", "other")], false),
        (&file, vec![Row::new(STAT, "Cargo.toml", "now")], false),
        (&node, vec![node.clone()], true),
        (&node, vec![], false),
    ] {
        assert_eq!(recorded(&rows, claim), expected, "{claim:?} in {rows:?}");
    }
}
