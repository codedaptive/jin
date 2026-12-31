use super::named_by_events;
use cjin_rows::{Row, DECL, ENV, LIST, WT};

#[test]
fn named_by_events_matches_only_the_row_or_a_listing_child() {
    let mut failed = Vec::new();
    for (label, kind, name, written, named, expected) in [
        ("written file", WT, "src/a.rs", &["src/a.rs"][..], &[][..], true),
        ("named file", WT, "src/a.rs", &[][..], &["src/a.rs"][..], false),
        ("written folder", LIST, "src", &["src"][..], &[][..], true),
        ("written child", LIST, "src", &["src/a.rs"][..], &[][..], false),
        ("named child", LIST, "src", &[][..], &["src/a.rs"][..], true),
        ("top child", LIST, ".", &[][..], &["a.rs"][..], true),
        ("nested child", LIST, ".", &[][..], &["src/a.rs"][..], false),
        ("file is not listing", WT, "src", &["src/a.rs"][..], &["src/a.rs"][..], false),
        ("other file", WT, "src/a.rs", &["other/b.rs"][..], &[][..], false),
        ("environment", ENV, "CI", &["CI"][..], &["CI"][..], false),
        ("declaration", DECL, "platform", &["platform"][..], &["platform"][..], false),
    ] {
        let row = Row::new(kind, name, "hash");
        let changes = cjin_rows::WatchedChanges {
            written: written.iter().map(|s| (*s).to_owned()).collect(),
            named: named.iter().map(|s| (*s).to_owned()).collect(),
            ..Default::default()
        };
        if named_by_events(&row, &changes) != expected { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
