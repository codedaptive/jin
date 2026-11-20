use toml::de::DeTable;

use crate::as_string::as_string;
use crate::value_error::ValueError;

fn read(text: &str) -> Result<String, ValueError> {
    let doc = DeTable::parse(text).unwrap();
    as_string(doc.get_ref().get("x").unwrap(), "x")
}

#[test]
fn a_basic_or_literal_string_is_its_decoded_text() {
    assert_eq!(read("x = \"a\\tb\""), Ok("a\tb".to_string()));
    assert_eq!(read("x = 'a\\b'"), Ok("a\\b".to_string()));
}

#[test]
fn a_value_that_is_not_a_string_is_an_error_at_its_start() {
    let expected = ValueError {
        at: 4,
        what: "`x` is not a string".to_string(),
        fix: "write x = \"...\"".to_string(),
    };
    assert_eq!(read("x = 5"), Err(expected.clone()));
    assert_eq!(read("x = [\"a\"]"), Err(expected));
}
