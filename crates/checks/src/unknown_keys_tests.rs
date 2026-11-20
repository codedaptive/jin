use toml::de::DeTable;

use crate::unknown_keys::unknown_keys;
use crate::value_error::ValueError;

#[test]
fn known_keys_give_no_error() {
    let doc = DeTable::parse("a = 1\nb = 2\n").unwrap();
    assert_eq!(unknown_keys(doc.get_ref(), &["a", "b", "c"]), Vec::new());
}

#[test]
fn each_unknown_key_is_an_error_at_the_key_listing_the_allowed_ones() {
    let doc = DeTable::parse("a = 1\nzz = 2\n").unwrap();
    let expected = ValueError {
        at: 6,
        what: "unknown field `zz`".to_string(),
        fix: "remove it, or use one of: a, b".to_string(),
    };
    assert_eq!(unknown_keys(doc.get_ref(), &["a", "b"]), vec![expected]);
}

#[test]
fn two_unknown_keys_give_two_errors() {
    let doc = DeTable::parse("x = 1\ny = 2\n").unwrap();
    let ats: Vec<usize> = unknown_keys(doc.get_ref(), &["a"]).iter().map(|e| e.at).collect();
    assert_eq!(ats, vec![0, 6]);
}
