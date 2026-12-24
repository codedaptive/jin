// codechi:test zut
use super::not_a_store;

#[test]
fn not_a_store_tells_a_sqlite_header_from_other_bytes() {
    let rows: [(&str, &[u8], bool); 6] = [
        ("sqlite header alone", b"SQLite format 3\0", false),
        ("sqlite header then more bytes", b"SQLite format 3\0\x10\x00\x02\x02rest of page", false),
        ("twenty random bytes", b"\x8f\x13\xa2\x07\xde\x55\x01\xc4\x9b\x3e\x72\xf0\x0d\x66\xb8\x21\x44\xe9\x5a\x17", true),
        ("empty", b"", false),
        ("short non-empty", b"SQLite", true),
        ("last header byte differs", b"SQLite format 3 ", true),
    ];
    for (name, header, expected) in rows {
        assert_eq!(not_a_store(header), expected, "{name}");
    }
}
