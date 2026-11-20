use toml::de::DeTable;

use crate::read_kind::read_kind;
use crate::value_error::ValueError;
use crate::Kind;

fn read(value: &str) -> Result<Kind, ValueError> {
    let text = format!("kind = {value}");
    let doc = DeTable::parse(&text).unwrap();
    read_kind(doc.get_ref().get("kind").unwrap(), "kind")
}

#[test]
fn each_of_the_five_kinds_is_read() {
    let cases = [
        ("test", Kind::Test),
        ("command", Kind::Command),
        ("drive", Kind::Drive),
        ("measure", Kind::Measure),
        ("model", Kind::Model),
    ];
    for (word, kind) in cases {
        assert_eq!(read(&format!("\"{word}\"")), Ok(kind));
    }
}

#[test]
fn another_word_is_an_error_listing_the_five() {
    let expected = ValueError {
        at: 7,
        what: "unknown kind `unit`".to_string(),
        fix: "use one of: test, command, drive, measure, model".to_string(),
    };
    assert_eq!(read("\"unit\""), Err(expected));
}

#[test]
fn a_kind_that_is_not_a_string_is_an_error() {
    assert_eq!(read("1").map_err(|e| e.what), Err("`kind` is not a string".to_string()));
}
