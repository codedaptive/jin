use toml::de::DeTable;

use crate::as_bool::as_bool;
use crate::value_error::ValueError;

fn read(text: &str) -> Result<bool, ValueError> {
    let doc = DeTable::parse(text).unwrap();
    as_bool(doc.get_ref().get("x").unwrap(), "x")
}

#[test]
fn true_and_false_are_read() {
    assert_eq!(read("x = true"), Ok(true));
    assert_eq!(read("x = false"), Ok(false));
}

#[test]
fn a_value_that_is_not_a_boolean_is_an_error_at_its_start() {
    let expected = ValueError {
        at: 4,
        what: "`x` is not true or false".to_string(),
        fix: "write x = true or x = false".to_string(),
    };
    assert_eq!(read("x = \"yes\""), Err(expected.clone()));
    assert_eq!(read("x = 1"), Err(expected));
}
