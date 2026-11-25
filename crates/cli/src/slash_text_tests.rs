use std::path::PathBuf;

use crate::slash_text;

#[test]
fn slash_text_cases() {
    let rows: Vec<(&str, PathBuf, &str)> = vec![
        (
            "nested relative path",
            ["validation", "tensile", "unit-4e545960f1bffc13"].iter().collect(),
            "validation/tensile/unit-4e545960f1bffc13",
        ),
        ("single name", PathBuf::from("demo"), "demo"),
        ("empty path", PathBuf::new(), ""),
    ];
    for (name, path, want) in rows {
        assert_eq!(slash_text(&path), want, "row: {name}");
    }
}
