use toml::de::DeTable;

use crate::read_id::read_id;
use crate::value_error::ValueError;

fn read(value: &str) -> Result<String, ValueError> {
    let text = format!("id = {value}");
    let doc = DeTable::parse(&text).unwrap();
    read_id(doc.get_ref().get("id").unwrap(), "id")
}

#[test]
fn letters_digits_dots_underscores_and_dashes_make_an_id() {
    assert_eq!(read("\"store-unit_2.x\""), Ok("store-unit_2.x".to_string()));
    assert_eq!(read("\"a..b\""), Ok("a..b".to_string()));
    assert_eq!(read("\"a-b\""), Ok("a-b".to_string()));
}

#[test]
fn an_id_that_starts_with_a_dash_is_an_error_at_its_value() {
    let expected =
        ValueError { at: 5, what: "the id starts with '-'".to_string(), fix: "rename it".to_string() };
    for value in ["\"-x\"", "\"--all\""] {
        assert_eq!(read(value), Err(expected.clone()), "id = {value}");
    }
}

#[test]
fn an_id_that_is_not_a_folder_name_is_an_error_at_its_value() {
    let expected = ValueError {
        at: 5,
        what: "the id is not a folder name".to_string(),
        fix: "use letters, digits, '.', '_' and '-'".to_string(),
    };
    for value in ["\"\"", "\".hidden\"", "\"..\"", "\"a/b\"", "\"a b\"", "\"caf\u{e9}\"", "\"a:b\""] {
        assert_eq!(read(value), Err(expected.clone()), "id = {value}");
    }
}

#[test]
fn an_id_that_is_not_a_string_is_an_error() {
    let expected =
        ValueError { at: 5, what: "`id` is not a string".to_string(), fix: "write id = \"...\"".to_string() };
    assert_eq!(read("7"), Err(expected));
}
