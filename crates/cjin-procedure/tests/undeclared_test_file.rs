// codechi:test zut
use cjin_procedure::{declared_level, undeclared_test_file, Known::*};
use std::collections::BTreeMap;

#[test]
fn declared_level_reads_the_header_line_of_a_listed_level() {
    let levels = ["zut".to_string(), "zit".to_string(), "rit".to_string()];
    for (row, text, expected) in [
        ("rust", "// codechi:test zit\nuse a;\n", Some("zit")),
        ("python", "# codechi:test rit\nimport a\n", Some("rit")),
        ("after comments and blanks", "// licence\n\n#!/usr/bin/env x\n// codechi:test zut\nfn a() {}\n", Some("zut")),
        ("after code", "use a;\n// codechi:test zut\n", None),
        ("after an attribute", "#![cfg(unix)]\n// codechi:test zut\n", None),
        ("word not in levels", "// codechi:test unit\n", None),
        ("two words", "// codechi:test zut zit\n", None),
        ("no declaration", "// a test\nfn a() {}\n", None),
        ("empty", "", None),
    ] {
        assert_eq!(declared_level(text.as_bytes(), &levels).as_deref(), expected, "{row}");
    }
}

#[test]
fn only_an_undeclared_file_listed_as_a_test_is_an_undeclared_test_file() {
    let declared = BTreeMap::from([("a/one_tests.rs".to_string(), "zut")]);
    let empty = BTreeMap::new();
    for (row, file, levels, listed, expected) in [
        ("declared", "a/one_tests.rs", &declared, Test, false),
        ("test module listed", "a/one_tests.rs", &empty, Test, true),
        ("listed test", "a/test_loose.py", &empty, Test, true),
        ("product test", "a/src.rs", &empty, Product, false),
        ("empty module", "a/one_tests.rs", &empty, NoTest, false),
    ] {
        assert_eq!(undeclared_test_file(file, levels, listed), expected, "{row}");
    }
}
