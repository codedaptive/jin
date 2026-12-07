use std::collections::BTreeMap;

use crate::test_file::file;
use crate::test_reader::TestReader;
use crate::{propose_check_file_with_also, read_checks, CheckFile, Proposal};

#[test]
fn propose_check_file_with_also_writes_also_lines_that_read_back() {
    let reader = TestReader {
        entries: vec![
            file("Cargo.toml", b"[workspace]\nmembers = [\"crates/alpha\"]\n"),
            file("crates/alpha/Cargo.toml", b"[package]\nname = \"alpha\"\n"),
            file("crates/alpha/src/lib.rs", b""),
            file("crates/alpha/tests/a.rs", b""),
            file("conftest.py", b""),
        ],
        refused: vec![],
    };
    let also: BTreeMap<String, Vec<String>> = [
        ("alpha-unit", vec!["src/*.rs", "fixtures/a.txt", "jin.toml", "data/", "a?b", "validation/jin/x"]),
        ("alpha-integration", vec!["sub/jin.toml", "t*"]),
        ("pytest", vec!["scripts/run.sh", "odd \"x\\y", "line\nbreak\u{1}tab\t"]),
        ("ghost", vec!["never"]),
    ]
    .into_iter()
    .map(|(id, paths)| (id.to_owned(), paths.into_iter().map(str::to_owned).collect()))
    .collect();
    let text = match propose_check_file_with_also(&reader, &also) {
        Ok(Proposal::File { text, .. }) => text,
        other => panic!("got {other:?}"),
    };
    let checked = read_checks(&[CheckFile { path: "jin.toml".into(), text: text.clone() }], &|_: &str| false);
    assert!(checked.problems.is_empty(), "problems {:?} in\n{text}", checked.problems);
    // Each check's also as read back: the cover globs and never-covered paths left out, `data/` normalised to
    // `data`; the quote, backslash and controls unescaped.
    let rows: [(&str, &[&str]); 3] = [
        ("alpha-unit", &["fixtures/a.txt", "data"]),
        ("alpha-integration", &[]),
        ("pytest", &["scripts/run.sh", "odd \"x\\y", "line\nbreak\u{1}tab\t"]),
    ];
    let got: Vec<(&str, Vec<&str>)> =
        checked.checks.iter().map(|check| (check.id.as_str(), check.also.iter().map(String::as_str).collect())).collect();
    let want: Vec<(&str, Vec<&str>)> = rows.iter().map(|(id, paths)| (*id, paths.to_vec())).collect();
    assert_eq!(got, want, "in\n{text}");
}
