use crate::unquote_c_path::unquote_c_path;

#[test]
fn unquote_c_path_reads_each_text() {
    let rows: [(&[u8], Option<Vec<u8>>); 13] = [
        (br#""caf\303\251.rs""#, Some(vec![b'c', b'a', b'f', 0xC3, 0xA9, b'.', b'r', b's'])),
        (br#""a\"b\\c""#, Some(br#"a"b\c"#.to_vec())),
        (br#""\a\b\t\n\v\f\r""#, Some(vec![0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D])),
        (br#""dir/a b.rs""#, Some(b"dir/a b.rs".to_vec())),
        (br#""\377\000""#, Some(vec![0xFF, 0x00])),
        (b"plain.rs", None),
        (br#""open.rs"#, None),
        (br#""a.rs"x"#, None),
        (br#""a\q.rs""#, None),
        (br#""a\38.rs""#, None),
        (br#""a\30""#, None),
        (br#""\400""#, None),
        (br#""a\""#, None),
    ];
    for (text, expected) in rows {
        assert_eq!(unquote_c_path(text), expected, "{}", String::from_utf8_lossy(text));
    }
}
