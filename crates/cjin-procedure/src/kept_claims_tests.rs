use super::kept_claims;
use cjin_rows::{Row, CLAIM, NODE, STAT, WT};
use std::borrow::Cow;
use std::collections::BTreeSet;

#[test]
fn drops_only_claims_answered_by_kept_rows_of_this_key() {
    let file = Row::new(CLAIM, "a", "now");
    let zone = Row::new(NODE, "a", "now");
    let other = Row::new(CLAIM, "b", "now");
    let read = Row::new(WT, "a", "old");
    let claimed = Row::new(CLAIM, "a", "old");
    let node = Row::new(NODE, "a", "old");
    let stat = Row::new(STAT, "a", "f");
    let claims = [other.clone(), file.clone(), read.clone(), zone.clone()];
    let kept = BTreeSet::from([read.clone(), claimed.clone(), node.clone(), stat.clone()]);
    for (label, rows, expected, borrowed) in [
        ("read", vec![read.clone()], vec![other.clone(), read.clone(), zone.clone()], false),
        ("claim", vec![claimed], vec![other.clone(), read.clone(), zone.clone()], false),
        ("node", vec![node.clone()], vec![other.clone(), file, read.clone()], false),
        ("both", vec![node, read.clone()], vec![other, read], false),
        ("absent from key", vec![], claims.to_vec(), true),
        ("different hash", vec![Row::new(WT, "a", "different")], claims.to_vec(), true),
        ("stat", vec![stat], claims.to_vec(), true),
    ] {
        let required = kept_claims(&claims, &rows, &kept);
        assert_eq!(required.as_ref(), expected, "{label}");
        assert_eq!(matches!(required, Cow::Borrowed(_)), borrowed, "{label}");
    }
}
