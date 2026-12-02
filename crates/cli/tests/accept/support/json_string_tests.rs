use super::json_string::json_string;

#[test]
fn reads_a_plain_string_and_returns_the_index_past_it() {
    assert_eq!(json_string(br#"x"abc", 1"#, 1), Ok(("abc".to_string(), 6)));
}

#[test]
fn reads_every_escape() {
    let text = br#""q\" s\\ sl\/ b\b f\f n\n r\r t\t""#;
    assert_eq!(json_string(text, 0).unwrap().0, "q\" s\\ sl/ b\u{8} f\u{c} n\n r\r t\t");
}

#[test]
fn reads_unicode_escapes_and_surrogate_pairs() {
    assert_eq!(json_string(br#""\u00e9\ud83d\ude00""#, 0).unwrap().0, "é😀");
}

#[test]
fn keeps_raw_utf8() {
    assert_eq!(json_string("\"≈ —\"".as_bytes(), 0).unwrap().0, "≈ —");
}

#[test]
fn refuses_broken_strings() {
    assert!(json_string(br#""open"#, 0).is_err());
    assert!(json_string(br#""\x""#, 0).is_err());
    assert!(json_string(br#""\ud83d""#, 0).is_err());
    assert!(json_string(br#""\ude00""#, 0).is_err());
    assert!(json_string(br#""\u12""#, 0).is_err());
}
