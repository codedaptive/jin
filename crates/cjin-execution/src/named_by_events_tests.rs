use super::named_by_events;
use cjin_rows::{Row, DECL, ENV, LIST, WT};
use std::collections::BTreeSet;

#[test]
fn named_by_events_matches_only_the_row_or_a_listing_child() {
    let mut failed = Vec::new();
    for (kind, name, event, expected) in [
        (WT, "src/a.rs", "src/a.rs", true),
        (LIST, "src", "src/a.rs", true),
        (LIST, ".", "a.rs", true),
        (LIST, ".", "src/a.rs", false),
        (WT, "src", "src/a.rs", false),
        (WT, "src/a.rs", "other/b.rs", false),
        (ENV, "CI", "CI", false),
        (DECL, "platform", "platform", false),
    ] {
        let row = Row::new(kind, name, "hash");
        let events: BTreeSet<String> = [event.to_owned()].into();
        if named_by_events(&row, &events) != expected { failed.push((kind, name, event)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
