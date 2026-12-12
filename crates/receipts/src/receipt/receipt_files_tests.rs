use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use super::fixture_receipt::fixture_receipt;
use super::{receipt_files, seal_receipt, ReceiptFileError};

#[test]
fn receipt_files_returns_files_or_the_read_refusal() {
    let dir = TempDir::new().unwrap();
    let files = BTreeMap::from([
        ("src/a.rs".to_owned(), "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned()),
        ("src/b.rs".to_owned(), "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_owned()),
    ]);
    let mut fixture = fixture_receipt();
    fixture.code.files = files.clone();
    let sealed = super::legacy_with_files(seal_receipt(fixture));
    fs::write(dir.path().join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    let wrong = "0000000000000000";
    fs::write(dir.path().join(format!("{wrong}.json")), &sealed.text).unwrap();

    enum Expected {
        Files(BTreeMap<String, String>),
        Missing,
        Mismatch(ReceiptFileError),
    }
    type Row<'a> = (&'a str, &'a str, Expected);
    let rows: [Row<'_>; 3] = [
        ("sealed", &sealed.receipt.id, Expected::Files(files)),
        ("missing", "1111111111111111", Expected::Missing),
        ("wrong name", wrong, Expected::Mismatch(ReceiptFileError::NameMismatch {
            path: dir.path().join("0000000000000000.json"),
            name: wrong.into(), text_id: sealed.receipt.id.clone(),
        })),
    ];
    for (case, id, expected) in rows {
        let got = receipt_files(dir.path(), id);
        match expected {
            Expected::Files(files) => assert_eq!(got, Ok(files), "{case}"),
            Expected::Missing => assert!(matches!(got, Err(ReceiptFileError::Io { path, .. })
                if path == dir.path().join("1111111111111111.json")), "{case}"),
            Expected::Mismatch(error) => assert_eq!(got, Err(error), "{case}"),
        }
    }
}
