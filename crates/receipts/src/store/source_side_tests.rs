use std::fs::{self, File};
use std::io::{self, Read};

use tempfile::TempDir;

use super::{SourceSide, StageLogError};

#[test]
fn source_side_reads_the_file_and_names_the_source_on_a_failed_read() {
    // A directory opens on unix but reading it fails (EISDIR); Windows refuses to open a directory as a file, so that
    // row runs on unix only.
    let rows: [(&str, &str, Option<&[u8]>, bool); 2] = [
        ("bytes", "run.log", Some(b"abc"), true),
        ("a directory", "logs", None, cfg!(unix)),
    ];
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("run.log"), b"abc").unwrap();
    fs::create_dir(dir.path().join("logs")).unwrap();
    let failures: Vec<String> = rows
        .into_iter()
        .filter(|(_, _, _, runs)| *runs)
        .flat_map(|(case, name, bytes, _)| {
            let path = dir.path().join(name);
            let mut read = Vec::new();
            let checks = match (bytes, SourceSide(File::open(&path).unwrap()).read_to_end(&mut read)) {
                (Some(bytes), Ok(_)) => vec![("bytes", read == bytes)],
                (None, Err(error)) => {
                    let raw = File::open(&path).unwrap().read(&mut [0; 8]).unwrap_err();
                    vec![("side", side(&error) == "Source"), ("kind", error.kind() == raw.kind())]
                }
                _ => vec![("result", false)],
            };
            checks
                .into_iter()
                .filter(|(_, held)| !held)
                .map(move |(what, _)| format!("{case}: {what}"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(failures.is_empty(), "{failures:?}");
}

/// The side the error names, read the way `StageLogError` says a caller reads it.
fn side(error: &io::Error) -> &'static str {
    match error.get_ref().and_then(|inner| inner.downcast_ref::<StageLogError>()) {
        Some(StageLogError::Source(_)) => "Source",
        Some(StageLogError::Store(_)) => "Store",
        None => "none",
    }
}
