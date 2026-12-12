use std::fs::{self, File};
use std::io::{self, Write};

use tempfile::TempDir;

use super::{StageLogError, StoreSide};

type Op = fn(&mut StoreSide) -> io::Result<usize>;

#[test]
fn store_side_writes_the_bytes_and_names_the_store_on_a_failed_write() {
    // A file opened read-only refuses writes: EBADF on unix, PermissionDenied on Windows, so the kind is checked
    // against the OS error the side carries rather than a fixed one.
    let write: Op = |side| side.write(b"abc");
    let write_all: Op = |side| side.write_all(b"abc").map(|()| 3);
    let rows: [(&str, Op, bool, &[u8]); 4] = [
        ("write", write, false, b"abc"),
        ("write_all", write_all, false, b"abc"),
        ("write read-only", write, true, b""),
        ("write_all read-only", write_all, true, b""),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .flat_map(|(case, op, read_only, landed)| {
            let dir = TempDir::new().unwrap();
            let path = dir.path().join("run.log");
            let created = File::create(&path).unwrap();
            let file = if read_only { File::open(&path).unwrap() } else { created };
            let mut checks = match (read_only, op(&mut StoreSide(file))) {
                (false, Ok(written)) => vec![("written", written == 3)],
                (true, Err(error)) => vec![("side", side(&error) == "Store"), ("kind", kind_kept(&error))],
                _ => vec![("result", false)],
            };
            checks.push(("landed", fs::read(&path).unwrap() == landed));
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

/// Whether the error carries the kind of the OS error inside it.
fn kind_kept(error: &io::Error) -> bool {
    match error.get_ref().and_then(|inner| inner.downcast_ref::<StageLogError>()) {
        Some(StageLogError::Source(inner) | StageLogError::Store(inner)) => error.kind() == inner.kind(),
        None => false,
    }
}
