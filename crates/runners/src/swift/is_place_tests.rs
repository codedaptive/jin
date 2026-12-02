use super::is_place::is_place;

#[test]
fn a_place_is_a_file_a_line_and_a_column() {
    let rows: &[(&str, bool)] = &[
        ("File.swift:7:53", true),
        ("/src/Tests/Lib Tests.swift:4:43", true),
        ("C:\\src\\Lib.swift:4:43", true),
        ("/src/XCTests.swift:5", false),
        (":4:43", false),
        ("File.swift:4:", false),
        ("File.swift:x:43", false),
    ];
    for (text, expected) in rows {
        assert_eq!(is_place(text), *expected, "{text}");
    }
}
