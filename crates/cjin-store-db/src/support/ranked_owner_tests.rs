// codechi:test zut
use super::predicates::values;
use super::ranked_owner::ranked_owner;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue};

#[test]
fn only_complete_links_receive_an_owner_rank() {
    for (key, expected) in [
        (Some(TypedValue::Text("k".into())), Some((true, "a", "group"))),
        (Some(TypedValue::Text(String::new())), None),
        (Some(TypedValue::Int(7)), None),
        (None, None),
    ] {
        let mut link = values(&[("scope", "group"), ("owner", "a")], &[]);
        if let Some(value) = &key { link.insert("key".into(), value.clone()); }
        assert_eq!(ranked_owner(&StorageRow::new(link)), expected, "{key:?}");
    }
}
