use std::collections::BTreeMap;

use toml::de::DeTable;

use crate::as_env::as_env;
use crate::value_error::ValueError;

fn read(text: &str) -> Result<BTreeMap<String, String>, ValueError> {
    let doc = DeTable::parse(text).unwrap();
    as_env(doc.get_ref().get("x").unwrap(), "x")
}

#[test]
fn an_inline_table_of_strings_is_its_variables_by_name() {
    let expected = BTreeMap::from([("A".to_string(), "1".to_string()), ("B".to_string(), "two".to_string())]);
    assert_eq!(read("x = { B = \"two\", A = \"1\" }"), Ok(expected));
}

#[test]
fn a_table_under_its_own_header_is_read_the_same() {
    let expected = BTreeMap::from([("SEARCH_BACKEND".to_string(), "sqlite".to_string())]);
    assert_eq!(read("[x]\nSEARCH_BACKEND = \"sqlite\"\n"), Ok(expected));
}

#[test]
fn a_value_that_is_not_a_table_is_an_error_at_its_start() {
    let expected = ValueError {
        at: 4,
        what: "`x` is not a table".to_string(),
        fix: "write x = { NAME = \"value\" }".to_string(),
    };
    assert_eq!(read("x = \"A=1\""), Err(expected));
}

#[test]
fn a_variable_that_is_not_a_string_is_an_error_at_its_value() {
    let expected = ValueError {
        at: 10,
        what: "the value of `A` in `x` is not a string".to_string(),
        fix: "write it in quotes".to_string(),
    };
    assert_eq!(read("x = { A = 1 }"), Err(expected));
}

#[test]
fn the_run_token_in_any_ascii_case_is_an_error_at_its_name() {
    let set_by_jin = |what: &str| {
        Err(ValueError { at: 6, what: what.to_string(), fix: "remove it from x".to_string() })
    };
    let rows = [
        (
            "the run token",
            "x = { CCJIN_RUN_TOKEN = \"x\" }",
            set_by_jin("`CCJIN_RUN_TOKEN` in `x` is set by Jin for each run"),
        ),
        (
            "the run token in lower case",
            "x = { ccjin_run_token = \"x\" }",
            set_by_jin("`ccjin_run_token` in `x` is set by Jin for each run"),
        ),
        (
            "a longer name that starts with the run token",
            "x = { CCJIN_RUN_TOKENS = \"x\" }",
            Ok(BTreeMap::from([("CCJIN_RUN_TOKENS".to_string(), "x".to_string())])),
        ),
    ];
    for (case, text, expected) in rows {
        assert_eq!(read(text), expected, "{case}");
    }
}
