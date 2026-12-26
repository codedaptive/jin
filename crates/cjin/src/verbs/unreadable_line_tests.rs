use super::unreadable_line::unreadable_line;

#[test]
fn names_unreadable_file_without_a_declaration_line() {
    for file in ["tests/a.rs", "some folder/test_b.py"] {
        let line = unreadable_line(file);
        assert!(line.contains(file), "{line}");
        assert!(line.contains("unreadable"), "{line}");
        assert!(!line.contains("codechi:test"), "{line}");
    }
}
