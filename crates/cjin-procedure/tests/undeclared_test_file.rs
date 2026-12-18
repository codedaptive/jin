// codechi:test zut
use cjin_procedure::{undeclared_test_file, Known::*};
use std::collections::BTreeMap;

#[test]
fn only_an_undeclared_file_a_listing_refuses_is_an_undeclared_test_file() {
    let declared = BTreeMap::from([("a/one_tests.rs".to_string(), "zut")]);
    let empty = BTreeMap::new();
    for (row, file, levels, listed, expected) in [
        ("declared", "a/one_tests.rs", &declared, Refused, false),
        ("test module listed", "a/one_tests.rs", &empty, Refused, true),
        ("listed test", "a/test_loose.py", &empty, Refused, true),
        ("product test", "a/src.rs", &empty, Product, false),
        ("empty module", "a/one_tests.rs", &empty, NoTest, false),
    ] {
        assert_eq!(undeclared_test_file(file, levels, listed), expected, "{row}");
    }
}
