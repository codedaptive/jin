use std::collections::HashMap;

use toml::de::DeTable;

use crate::parsed_file::ParsedFile;

#[test]
fn new_maps_each_check_tables_id_position_to_its_index() {
    let rows = [
        // The second table has no id; the third's id is indented two spaces.
        ("[[check]]\nid = \"a\"\nrun = \"x\"\n[[check]]\nrun = \"y\"\n[[check]]\n  id = \"c\"\n", vec![((2, 6), 0), ((7, 8), 2)]),
        // An inline array: the item `1` is not a table and has no id.
        ("check = [{ id = \"a\" }, 1, { id = \"b\" }]\n", vec![((1, 17), 0), ((1, 34), 2)]),
        ("other = 1\n", vec![]),
    ];
    for (text, ids) in rows {
        let parsed = ParsedFile::new(text);
        assert!(parsed.root.is_ok(), "{text:?}");
        assert_eq!(parsed.ids, ids.into_iter().collect::<HashMap<_, _>>(), "{text:?}");
    }
}

#[test]
fn new_keeps_the_parsers_error_for_text_that_is_not_toml() {
    let text = "[[check]]\nid = \"a\nrun = \"x\"\n";
    let parsed = ParsedFile::new(text);
    let error = parsed.root.unwrap_err();
    let expected = DeTable::parse(text).unwrap_err();
    assert!(error.span().is_some());
    assert_eq!((error.span(), error.message()), (expected.span(), expected.message()));
    assert_eq!(parsed.ids, HashMap::new());
}
