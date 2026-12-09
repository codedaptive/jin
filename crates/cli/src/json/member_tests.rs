use super::member;
use super::JsonValue;

#[test]
fn member_pairs_the_key_with_the_value() {
    let rows = [
        (member("verb", JsonValue::Str("clean".to_owned())), ("verb".to_owned(), JsonValue::Str("clean".to_owned()))),
        (member("exit", JsonValue::Int(5)), ("exit".to_owned(), JsonValue::Int(5))),
        (
            member("tests", JsonValue::Obj(vec![("passed".to_owned(), JsonValue::Int(3))])),
            ("tests".to_owned(), JsonValue::Obj(vec![("passed".to_owned(), JsonValue::Int(3))])),
        ),
    ];
    for (got, expected) in rows {
        assert_eq!(got, expected);
    }
}
