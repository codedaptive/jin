use super::moved_results_text::moved_results_text;
use std::path::Path;

#[test]
fn moved_results_text_names_the_path_from_the_top() {
    let top = Path::new("/work/repo");
    let rows: &[(&str, Option<&str>, Option<&str>)] = &[
        ("nothing moved", None, None),
        ("under top", Some("/work/repo/.jin/moved-results/1/results.xml"), Some(".jin/moved-results/1/results.xml")),
        (
            "a second move in the same millisecond, nested",
            Some("/work/repo/.jin/moved-results/1700000000000-2/out/results.xml"),
            Some(".jin/moved-results/1700000000000-2/out/results.xml"),
        ),
        ("not under top", Some("/elsewhere/results.xml"), Some("/elsewhere/results.xml")),
    ];
    for (name, moved, expected) in rows {
        assert_eq!(moved_results_text(moved.map(Path::new), top).as_deref(), *expected, "{name}");
    }
}
