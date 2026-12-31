// codechi:test zut
use super::chosen_rows;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Int, Null, Text}};

#[test]
fn unreadable_serials_do_not_consume_the_choice_of_zero() {
    for damage in [Text("0".into()), Blob(vec![0]), Null] {
        let rows = [damage, Int(7), Int(0)].map(|serial| StorageRow::from_pairs([("serial", serial)]));
        let selected = chosen_rows(rows.into(), [0].into());
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].get("serial"), Some(&Int(0)));
    }
}
