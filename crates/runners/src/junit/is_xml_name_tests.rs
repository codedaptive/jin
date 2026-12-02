use super::is_xml_name::is_xml_name;

#[test]
fn names_results_files_use_are_names() {
    for name in ["testsuite", "system-out", "x:y", "_a", "a.b", "case2", "é"] {
        assert!(is_xml_name(name), "{name}");
    }
}

#[test]
fn empty_and_bad_starts_and_bad_characters_are_not_names() {
    for name in ["", "1a", "-a", ".a", "a b", "a>", "a=b", "a/"] {
        assert!(!is_xml_name(name), "{name:?}");
    }
}
