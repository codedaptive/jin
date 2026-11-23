use crate::test_reader::TestReader;
use crate::{package_cover, propose_check_file, read_checks, CheckFile, Cover, EntryKind, Proposal, Shape};

fn file(path: &str, bytes: &[u8]) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, bytes.to_vec())
}

/// One proposed check: its id, the folder its package cover must hold (`None` when it covers the whole repository),
/// and its run words.
type Proposed = (&'static str, Option<&'static str>, &'static [&'static str]);

/// What `propose_check_file` gives for a repository.
#[derive(Debug)]
enum Want {
    /// A file with these shapes, which reads back as exactly these checks, in order.
    File(Vec<Shape>, Vec<Proposed>),
    NoShape(&'static str),
    /// An unresolved error: the message's start and end.
    Unresolved(&'static str, &'static str),
    ReadFailure,
}

/// How an unresolved message about a file that is not valid TOML ends, after the parser's own text.
const NOT_TOML_END: &str = "), so the check file proposal cannot read it: fix it, or write tensile.toml by hand";

/// A row's name, the repository's entries, the paths whose read is refused, and what `propose_check_file` gives.
type Row = (&'static str, Vec<(String, EntryKind, Vec<u8>)>, Vec<&'static str>, Want);

#[test]
fn propose_check_file_proposes_checks_that_read_back_and_resolve() {
    let rows: Vec<Row> = vec![
        (
            "virtual workspace",
            vec![
                file("Cargo.toml", b"[workspace]\nmembers = [\"crates/*\", \"tools/gen\"]\nexclude = [\"crates/old\"]\n"),
                file("README.md", b"# repo\n"),
                file("crates/alpha/Cargo.toml", b"[package]\nname = \"alpha\"\n"),
                file("crates/alpha/src/lib.rs", b""),
                file("crates/alpha/tests/a.rs", b""),
                file("crates/beta/Cargo.toml", b"[package]\nname = \"beta\"\n"),
                file("crates/beta/src/lib.rs", b""),
                file("crates/beta/src/main.rs", b""),
                file("crates/beta/tests/suite/main.rs", b""),
                file("crates/empty/Cargo.toml", b"[package]\nname = \"empty\"\n"),
                file("crates/empty/README.md", b""),
                file("crates/my tool/Cargo.toml", b"[package]\nname = \"tool\"\n"),
                file("crates/my tool/src/lib.rs", b""),
                file("crates/old/Cargo.toml", b"[package\n"),
                file("tools/gen/Cargo.toml", b"[package]\nname = \"gen\"\n"),
                file("tools/gen/src/main.rs", b""),
                file("fixtures/broken/Cargo.toml", b"[package\n"),
            ],
            vec![],
            Want::File(
                vec![Shape::CargoWorkspace],
                vec![
                    ("alpha-unit", Some("crates/alpha"), &["cargo", "test", "--manifest-path", "crates/alpha/Cargo.toml", "--lib"]),
                    (
                        "alpha-integration",
                        Some("crates/alpha"),
                        &["cargo", "test", "--manifest-path", "crates/alpha/Cargo.toml", "--test", "*"],
                    ),
                    (
                        "beta-unit",
                        Some("crates/beta"),
                        &["cargo", "test", "--manifest-path", "crates/beta/Cargo.toml", "--lib", "--bins"],
                    ),
                    (
                        "beta-integration",
                        Some("crates/beta"),
                        &["cargo", "test", "--manifest-path", "crates/beta/Cargo.toml", "--test", "*"],
                    ),
                    ("gen-unit", Some("tools/gen"), &["cargo", "test", "--manifest-path", "tools/gen/Cargo.toml", "--bins"]),
                    (
                        "tool-unit",
                        Some("crates/my tool"),
                        &["cargo", "test", "--manifest-path", "crates/my tool/Cargo.toml", "--lib"],
                    ),
                ],
            ),
        ),
        (
            "one package at the top",
            vec![
                file("Cargo.toml", b"[package]\nname = \"solo\"\n"),
                file("src/lib.rs", b""),
                file("tests/it.rs", b""),
            ],
            vec![],
            Want::File(
                vec![Shape::CargoWorkspace],
                vec![
                    ("solo-unit", Some("."), &["cargo", "test", "--manifest-path", "Cargo.toml", "--lib"]),
                    ("solo-integration", Some("."), &["cargo", "test", "--manifest-path", "Cargo.toml", "--test", "*"]),
                ],
            ),
        ),
        (
            "pytest only",
            vec![file("pytest.ini", b"[pytest]\n"), file("tests/test_a.py", b"")],
            vec![],
            Want::File(vec![Shape::Pytest], vec![("pytest", None, &["pytest"])]),
        ),
        (
            "both",
            vec![
                file("Cargo.toml", b"[package]\nname = \"mixed\"\n"),
                file("src/lib.rs", b""),
                file("conftest.py", b""),
            ],
            vec![],
            Want::File(
                vec![Shape::CargoWorkspace, Shape::Pytest],
                vec![
                    ("mixed-unit", Some("."), &["cargo", "test", "--manifest-path", "Cargo.toml", "--lib"]),
                    ("pytest", None, &["pytest"]),
                ],
            ),
        ),
        (
            "neither",
            vec![file("README.md", b"# repo\n"), file("src/main.go", b"")],
            vec![],
            Want::NoShape(
                "no Cargo.toml and no pytest configuration (pyproject.toml [tool.pytest.ini_options], pytest.ini, \
                 setup.cfg [tool:pytest], tox.ini [pytest] or conftest.py) at the top of the repository",
            ),
        ),
        (
            "top Cargo.toml not TOML",
            vec![file("Cargo.toml", b"[package\n")],
            vec![],
            Want::Unresolved("Cargo.toml is not valid TOML (", NOT_TOML_END),
        ),
        (
            "pyproject.toml not TOML",
            vec![file("pyproject.toml", b"[tool\n")],
            vec![],
            Want::Unresolved("pyproject.toml is not valid TOML (", NOT_TOML_END),
        ),
        (
            "top Cargo.toml refused",
            vec![file("Cargo.toml", b"[package]\nname = \"solo\"\n")],
            vec!["Cargo.toml"],
            Want::ReadFailure,
        ),
    ];
    let mut failures = Vec::new();
    for (name, entries, refused, want) in rows {
        let reader = TestReader { entries, refused };
        let got = propose_check_file(&reader);
        let wrong = match (&got, &want) {
            (Ok(Proposal::File { shapes, text }), Want::File(want_shapes, checks)) => {
                if shapes != want_shapes {
                    Some(format!("shapes {shapes:?}"))
                } else {
                    reads_back(&reader, text, checks)
                }
            }
            (Ok(Proposal::NoShape { why }), Want::NoShape(want_why)) => (why != want_why).then(|| format!("why {why}")),
            (Err(e), Want::Unresolved(start, end)) => {
                let message = e.to_string();
                (e.is_read_failure() || !message.starts_with(start) || !message.ends_with(end))
                    .then(|| format!("error {e}"))
            }
            (Err(e), Want::ReadFailure) => (!e.is_read_failure()).then(|| format!("error {e}")),
            _ => Some(format!("got {got:?}")),
        };
        if let Some(wrong) = wrong {
            failures.push(format!("{name}: want {want:?}, {wrong}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// What is wrong with `text` read back as `tensile.toml` against the expected checks, or `None` when nothing is: a
/// problem, a different id or run, a package check whose cover names a package or does not resolve to hold its
/// folder, or a cover of another kind than expected.
fn reads_back(reader: &TestReader, text: &str, expected: &[Proposed]) -> Option<String> {
    let in_repo = |path: &str| reader.entries.iter().any(|(entry, kind, _)| entry == path && *kind == EntryKind::File);
    let checked = read_checks(&[CheckFile { path: "tensile.toml".into(), text: text.to_owned() }], &in_repo);
    if !checked.problems.is_empty() {
        return Some(format!("problems {:?}", checked.problems));
    }
    let ids: Vec<&str> = checked.checks.iter().map(|check| check.id.as_str()).collect();
    let want_ids: Vec<&str> = expected.iter().map(|(id, _, _)| *id).collect();
    if ids != want_ids {
        return Some(format!("ids {ids:?}"));
    }
    for (check, (id, folder, run)) in checked.checks.iter().zip(expected) {
        if check.run != *run {
            return Some(format!("{id} runs {:?}", check.run));
        }
        let cover = match (&check.cover, folder) {
            (Cover::Package(None), Some(folder)) => package_cover(check, reader).map(|paths| paths.iter().any(|p| p == folder)),
            (Cover::Repository, None) => Ok(true),
            _ => Ok(false),
        };
        if cover != Ok(true) {
            return Some(format!("{id} covers {:?}, package cover {cover:?}", check.cover));
        }
    }
    None
}
