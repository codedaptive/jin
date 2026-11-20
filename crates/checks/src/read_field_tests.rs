use toml::de::DeTable;

use crate::as_bool::as_bool;
use crate::read_field::read_field;
use crate::value_error::ValueError;

#[test]
fn an_absent_field_is_none_and_adds_no_error() {
    let doc = DeTable::parse("other = 1").unwrap();
    let mut errors = Vec::new();
    assert_eq!(read_field(doc.get_ref(), "flag", &mut errors, as_bool), None);
    assert_eq!(errors, Vec::new());
}

#[test]
fn a_present_field_is_read_by_its_reader() {
    let doc = DeTable::parse("flag = true").unwrap();
    let mut errors = Vec::new();
    assert_eq!(read_field(doc.get_ref(), "flag", &mut errors, as_bool), Some(true));
    assert_eq!(errors, Vec::new());
}

#[test]
fn a_refused_field_is_none_and_its_error_is_kept_after_earlier_ones() {
    let doc = DeTable::parse("flag = 3").unwrap();
    let earlier = ValueError { at: 0, what: "w".to_string(), fix: "f".to_string() };
    let mut errors = vec![earlier.clone()];
    assert_eq!(read_field(doc.get_ref(), "flag", &mut errors, as_bool), None);
    let refused = ValueError {
        at: 7,
        what: "`flag` is not true or false".to_string(),
        fix: "write flag = true or flag = false".to_string(),
    };
    assert_eq!(errors, vec![earlier, refused]);
}
