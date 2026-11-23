use crate::read_toml_file::read_toml_file;
use crate::test_reader::TestReader;
use crate::EntryKind;

fn file(path: &str, bytes: &[u8]) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, bytes.to_vec())
}

/// What a folder's `pyproject.toml` reads as: its `[project] name`, no file, or an error.
#[derive(Debug)]
enum Want {
    Name(Option<&'static str>),
    /// An unresolved error: the message's start and end.
    Unresolved(&'static str, &'static str),
    /// An unresolved error: the whole message.
    UnresolvedWhole(&'static str),
    /// A read failure: the whole message.
    ReadFailure(&'static str),
}

#[test]
fn read_toml_file_reads_the_named_file_or_names_the_readers_fix() {
    let reader = TestReader {
        entries: vec![
            file("pyproject.toml", b"[project]\nname = \"top\"\n"),
            file("py/pyproject.toml", b"[project]\nname = \"inner\"\n"),
            file("docs/README.md", b"no pyproject here"),
            file("bad/pyproject.toml", b"[project\n"),
            file("refused/pyproject.toml", b"[project]\nname = \"hidden\"\n"),
            ("link/pyproject.toml".into(), EntryKind::Link, b"../pyproject.toml".to_vec()),
            file("latin/pyproject.toml", b"[project]\nname = \"caf\xe9\"\n"),
        ],
        refused: vec!["refused/pyproject.toml"],
    };
    let rows: [(&str, Want); 7] = [
        (".", Want::Name(Some("top"))),
        ("py", Want::Name(Some("inner"))),
        ("docs", Want::Name(None)),
        (
            "bad",
            Want::Unresolved(
                "bad/pyproject.toml is not valid TOML (",
                "), so the check file proposal cannot read it: fix it, or write tensile.toml by hand",
            ),
        ),
        (
            "refused",
            Want::ReadFailure(
                "refused/pyproject.toml could not be read (refused): check that git can read the repository, then run again",
            ),
        ),
        (
            "link",
            Want::UnresolvedWhole(
                "link/pyproject.toml is a link or a submodule, not a file, so the check file proposal cannot read it: \
                 fix it, or write tensile.toml by hand",
            ),
        ),
        (
            "latin",
            Want::UnresolvedWhole(
                "latin/pyproject.toml is not UTF-8, so the check file proposal cannot read it: fix it, or write \
                 tensile.toml by hand",
            ),
        ),
    ];
    let mut failures = Vec::new();
    for (folder, want) in rows {
        let got = read_toml_file(
            &reader,
            folder,
            "pyproject.toml",
            "the check file proposal",
            "fix it, or write tensile.toml by hand",
            |t| t["project"].get_ref()["name"].get_ref().as_str().unwrap_or("").to_owned(),
        );
        let matches = match (&got, &want) {
            (Ok(name), Want::Name(expected)) => name.as_deref() == *expected,
            (Err(e), Want::Unresolved(start, end)) => {
                !e.is_read_failure() && e.to_string().starts_with(start) && e.to_string().ends_with(end)
            }
            (Err(e), Want::UnresolvedWhole(message)) => !e.is_read_failure() && e.to_string() == *message,
            (Err(e), Want::ReadFailure(message)) => e.is_read_failure() && e.to_string() == *message,
            _ => false,
        };
        if !matches {
            failures.push(format!("{folder:?}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
