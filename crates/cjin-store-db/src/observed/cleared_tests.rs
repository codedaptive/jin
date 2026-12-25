// codechi:test zut
use super::cleared;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};

#[test]
fn only_a_nonzero_int_flag_is_cleared() {
    for (case, flag, expected) in [
        ("one", Some(Int(1)), true),
        ("zero", Some(Int(0)), false),
        ("text", Some(Text("1".into())), false),
        ("absent", None, false),
    ] {
        let row = StorageRow { values: flag.map(|flag| ("forgotten".to_string(), flag)).into_iter().collect() };
        assert_eq!(cleared(&row), expected, "{case}");
    }
}
