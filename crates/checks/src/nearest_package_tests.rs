use crate::nearest_package::nearest_package;
use crate::test_reader::TestReader;
use crate::EntryKind;

#[test]
fn nearest_package_finds_the_first_package_going_up() {
    let file = |path: &str, text: &str| (path.to_owned(), EntryKind::File, text.as_bytes().to_vec());
    let rows = [
        ("in the check file's folder", vec![file("tools/Cargo.toml", "[package]\nname = \"t\"\n")], Ok("tools")),
        ("found going up", vec![file("Cargo.toml", "[package]\nname = \"top\"\n")], Ok(".")),
        (
            "none",
            vec![file("crates/app/Cargo.toml", "[package]\nname = \"app\"\n")],
            Err("no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover"),
        ),
    ];
    let mut failures = Vec::new();
    for (case, entries, want) in rows {
        let reader = TestReader { entries, refused: Vec::new() };
        let got = nearest_package(&reader, "tools/jin.toml");
        let ok = match (&got, want) {
            (Ok(folder), Ok(want)) => folder == want,
            (Err(why), Err(want)) => why.to_string() == want && why.is_no_package(),
            _ => false,
        };
        if !ok {
            failures.push(format!("{case}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
