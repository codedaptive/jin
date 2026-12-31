// codechi:test zut
use super::{prune_position, StorageRow};
use ccsrv_db::persistence_kit::TypedValue::{Blob, Int, Null, Text};

#[test]
fn prune_position_resumes_only_from_a_readable_list() {
    let mut unread = Vec::new();
    assert!(prune_position(None, &mut unread).is_empty());
    assert!(unread.is_empty());
    for (cell, expected, reason) in [
        (Some(Text(r#"["receipts","zone","zut"]"#.into())), vec!["receipts", "zone", "zut"], None),
        (Some(Text("[]".into())), vec![], None),
        (None, vec![], Some("it has no position")),
        (Some(Null), vec![], Some("it has no position")),
        (Some(Blob(vec![0xff])), vec![], Some("its position cannot be read")),
        (Some(Text("[".into())), vec![], Some("its position cannot be parsed")),
        (Some(Text(r#"["tests",42]"#.into())), vec![], Some("its position cannot be parsed")),
    ] {
        let row = StorageRow::from_pairs([("slot", Int(1))].into_iter().chain(cell.map(|v| ("cursor", v))));
        let mut unread = Vec::new();
        assert_eq!(prune_position(Some(&row), &mut unread), expected, "{row:?}");
        let reasons: Vec<_> = unread.iter().map(|item| item.unread.reason.as_str()).collect();
        assert_eq!(reasons, reason.as_slice(), "{row:?}");
    }
}
