use crate::has_pytest::has_pytest;
use crate::test_reader::TestReader;
use crate::EntryKind;

fn file(path: &str, bytes: &[u8]) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, bytes.to_vec())
}

/// What `has_pytest` gives for a repository.
#[derive(Debug)]
enum Want {
    Is(bool),
    /// An unresolved error: the message's start and end.
    Unresolved(&'static str, &'static str),
    /// A read failure: the whole message.
    ReadFailure(&'static str),
}

/// A row's name, the repository's entries, the paths whose read is refused, and what `has_pytest` gives.
type Row = (&'static str, Vec<(String, EntryKind, Vec<u8>)>, Vec<&'static str>, Want);

#[test]
fn has_pytest_finds_any_one_marker_at_the_top() {
    let pyproject_end = "), so the check file proposal cannot read it: fix it, or write tensile.toml by hand";
    let rows: Vec<Row> = vec![
        (
            "pyproject table",
            vec![file("pyproject.toml", b"[project]\nname = \"x\"\n\n[tool.pytest.ini_options]\naddopts = \"-q\"\n")],
            vec![],
            Want::Is(true),
        ),
        ("pytest.ini", vec![file("pytest.ini", b"[pytest]\n")], vec![], Want::Is(true)),
        ("conftest.py", vec![file("conftest.py", b"import pytest\n")], vec![], Want::Is(true)),
        ("setup.cfg", vec![file("setup.cfg", b"[metadata]\nname = x\n  [tool:pytest]  \n")], vec![], Want::Is(true)),
        ("tox.ini", vec![file("tox.ini", b"[tox]\nenvlist = py3\n[pytest]\n")], vec![], Want::Is(true)),
        ("none", vec![file("README.md", b"[pytest]\n")], vec![], Want::Is(false)),
        (
            "pyproject without the table",
            vec![file("pyproject.toml", b"[tool.black]\nline-length = 88\n")],
            vec![],
            Want::Is(false),
        ),
        ("setup.cfg other section", vec![file("setup.cfg", b"[tool:pytest-extra]\n")], vec![], Want::Is(false)),
        ("tox.ini testenv only", vec![file("tox.ini", b"[testenv]\ncommands = pytest\n")], vec![], Want::Is(false)),
        ("conftest.py in a subfolder", vec![file("tests/conftest.py", b"")], vec![], Want::Is(false)),
        (
            "pyproject not TOML beside conftest.py",
            vec![file("pyproject.toml", b"[tool\n"), file("conftest.py", b"")],
            vec![],
            Want::Unresolved("pyproject.toml is not valid TOML (", pyproject_end),
        ),
        (
            "setup.cfg refused",
            vec![file("setup.cfg", b"[tool:pytest]\n")],
            vec!["setup.cfg"],
            Want::ReadFailure("setup.cfg could not be read (refused): check that git can read the repository, then run again"),
        ),
    ];
    let mut failures = Vec::new();
    for (name, entries, refused, want) in rows {
        let got = has_pytest(&TestReader { entries, refused });
        let matches = match (&got, &want) {
            (Ok(found), Want::Is(expected)) => found == expected,
            (Err(e), Want::Unresolved(start, end)) => {
                !e.is_read_failure() && e.to_string().starts_with(start) && e.to_string().ends_with(end)
            }
            (Err(e), Want::ReadFailure(message)) => e.is_read_failure() && e.to_string() == *message,
            _ => false,
        };
        if !matches {
            failures.push(format!("{name}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
