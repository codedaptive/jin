// codechi:test zut
use super::record_id;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::StorageRow;

#[test]
fn only_text_ids_are_returned() {
    for (case, fields, expected) in [
        ("text", values(&[("id", "idx1")], &[]), "idx1"),
        ("missing", values(&[], &[]), ""),
        ("integer", values(&[], &[("id", 1)]), ""),
    ] {
        assert_eq!(record_id(&StorageRow::new(fields)), expected, "{case}");
    }
}
