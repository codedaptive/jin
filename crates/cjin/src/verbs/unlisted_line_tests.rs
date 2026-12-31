use super::unlisted_line::unlisted_line;

#[test]
fn names_file_word_and_configured_levels_in_order() {
    for (file, word, levels, expected) in [
        ("t.py", "unit", vec!["zut".into(), "zit".into(), "rit".into()],
            "t.py declares level unit, which jin.toml does not list (levels: zut, zit, rit), so it is read as no declaration \
             and runs at every level its place allows. Declare one of: zut, zit, rit."),
        ("tests/a.rs", "zit", vec!["unit".into()],
            "tests/a.rs declares level zit, which jin.toml does not list (levels: unit), so it is read as no declaration \
             and runs at every level its place allows. Declare one of: unit."),
    ] {
        assert_eq!(unlisted_line(file, word, &levels), expected, "{file}");
    }
}
