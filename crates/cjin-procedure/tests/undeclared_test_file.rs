// codechi:test zut
use cjin_procedure::{undeclared_test_file, Known::*};
use std::collections::BTreeMap;

#[test]
fn declarations_and_listings_take_priority_over_names() {
    let declared = BTreeMap::from([("a/one_tests.rs".to_string(), "zut")]);
    let empty = BTreeMap::new();
    for (row, file, levels, listed, expected) in [
        ("declared", "a/one_tests.rs", &declared, Some(Refused), false),
        ("module name", "a/one_tests.rs", &empty, None, true),
        ("listed test", "a/test_loose.py", &empty, Some(Refused), true),
        ("product test", "a/src.rs", &empty, Some(Product), false),
        ("source name", "a/src.rs", &empty, None, false),
        ("empty module", "a/one_tests.rs", &empty, Some(NoTest), false),
    ] {
        assert_eq!(undeclared_test_file(file, levels, listed), expected, "{row}");
    }
}
