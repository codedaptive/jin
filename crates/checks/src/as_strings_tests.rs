use toml::de::DeTable;

use crate::as_strings::as_strings;
use crate::value_error::ValueError;

fn read(text: &str) -> Result<Vec<String>, ValueError> {
    let doc = DeTable::parse(text).unwrap();
    as_strings(doc.get_ref().get("x").unwrap(), "x")
}

#[test]
fn a_list_of_strings_is_its_items_in_order() {
    assert_eq!(read("x = [\"b\", 'a']"), Ok(vec!["b".to_string(), "a".to_string()]));
    assert_eq!(read("x = []"), Ok(Vec::new()));
}

#[test]
fn a_value_that_is_not_a_list_is_an_error_at_its_start() {
    let expected = ValueError {
        at: 4,
        what: "`x` is not a list of strings".to_string(),
        fix: "write x = [\"...\"]".to_string(),
    };
    assert_eq!(read("x = \"a\""), Err(expected));
}

#[test]
fn an_item_that_is_not_a_string_is_an_error_at_the_item() {
    let expected = ValueError {
        at: 10,
        what: "an item of `x` is not a string".to_string(),
        fix: "write it in quotes".to_string(),
    };
    assert_eq!(read("x = [\"a\", 3]"), Err(expected));
}
