use super::{Database, Row, ENV};
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Text}};

#[test]
fn receipt_metadata_separates_the_settings_digest_and_rejects_an_unreadable_value() {
    let row = |name: &str, value| StorageRow { values: [
        ("name".into(), Text(name.into())), ("value".into(), value),
    ].into() };
    let env = || row("A", Text("hash".into()));
    let digest = |value| row("=config_digest", value);
    assert_eq!(Database::read_receipt_metadata(vec![env()]), Ok((vec![Row::new(ENV, "A", "hash")], None)));
    assert_eq!(Database::read_receipt_metadata(vec![digest(Text("cfg".into())), env()]),
        Ok((vec![Row::new(ENV, "A", "hash")], Some("cfg".into()))));
    let reason = Database::read_receipt_metadata(vec![env(), digest(Blob(vec![0xff]))]).unwrap_err();
    assert!(reason.contains("value"), "{reason}");
}
