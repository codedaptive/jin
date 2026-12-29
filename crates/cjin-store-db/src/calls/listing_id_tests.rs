// codechi:test zut
use super::listing_id;

#[test]
fn a_listing_id_keeps_source_and_key_apart() {
    for (source, key, expected) in [
        ("source", "l1", r#"["source","l1"]"#),
        ("a\",\"b", "c", r#"["a\",\"b","c"]"#),
        ("a", "b\",\"c", r#"["a","b\",\"c"]"#),
    ] {
        assert_eq!(listing_id(source, key).unwrap(), expected, "{source} {key}");
    }
}
