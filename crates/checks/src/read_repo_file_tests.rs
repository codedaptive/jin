use crate::read_repo_file::read_repo_file;
use crate::test_reader::TestReader;
use crate::EntryKind;

/// A path, and what reading it gives: the bytes, or a read failure's whole message.
type Row = (&'static str, Result<&'static [u8], &'static str>);

#[test]
fn read_repo_file_gives_the_bytes_or_names_the_file_it_could_not_read() {
    let reader = TestReader {
        entries: vec![
            ("setup.cfg".into(), EntryKind::File, b"[tool:pytest]\n".to_vec()),
            ("crates/app/Cargo.toml".into(), EntryKind::File, b"[package]\n".to_vec()),
        ],
        refused: vec!["crates/app/Cargo.toml"],
    };
    let rows: [Row; 2] = [
        ("setup.cfg", Ok(b"[tool:pytest]\n")),
        (
            "crates/app/Cargo.toml",
            Err("crates/app/Cargo.toml could not be read (refused): check that git can read the repository, then run again"),
        ),
    ];
    let mut failures = Vec::new();
    for (path, want) in rows {
        let got = read_repo_file(&reader, path).map_err(|e| (e.to_string(), e.is_read_failure()));
        let want = want.map(<[u8]>::to_vec).map_err(|message| (message.to_owned(), true));
        if got != want {
            failures.push(format!("{path}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
