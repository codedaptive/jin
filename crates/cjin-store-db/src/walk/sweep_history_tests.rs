// codechi:test zut
use super::{invocation_start, StorageRow, TypedValue::Text};

#[test]
fn only_a_parseable_invocation_supplies_an_age_in_whole_milliseconds() {
    for (id, expected) in [
        ("00000000001e847f-01-02", Ok(("00000000001e847f-01-02", 1))),
        ("not-hex", Err("its id cannot be parsed".to_owned())),
    ] {
        let row = StorageRow::from_pairs([("id", Text(id.into()))]);
        assert_eq!(invocation_start(&row), expected, "{id}");
    }
}
