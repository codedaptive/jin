use std::io::{Cursor, ErrorKind};

use super::blob_id_from_reader;

#[test]
fn known_blob_ids() {
    for (label, bytes, len, expected) in [
        ("empty", &b""[..], 0, "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"),
        ("hello", &b"hello\n"[..], 6, "ce013625030ba8dba906f756967f9e9ca394464a"),
    ] {
        assert_eq!(blob_id_from_reader(&mut Cursor::new(bytes), len).unwrap(), expected, "{label}");
    }
}

#[test]
fn mismatched_lengths_are_refused() {
    for (label, len) in [("short reader", 7), ("extra bytes", 5)] {
        let error = blob_id_from_reader(&mut Cursor::new(b"hello\n"), len).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "{label}");
    }
}
