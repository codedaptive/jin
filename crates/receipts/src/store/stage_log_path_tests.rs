use std::fs;
use std::process;

use tempfile::TempDir;

use crate::receipt::{log_part_from_path, LogPart};

use super::open_store;

#[test]
fn stage_log_path_copies_the_log_into_tmp_with_the_log_part_of_its_bytes() {
    // Each hash worked out with `shasum -a 256` over the bytes. `chars` is the `String::from_utf8_lossy` count: c3 a9
    // is one "é"; ff and fe are each one U+FFFD and 00 one character.
    let rows: [(&str, &[u8], u64, &str); 3] = [
        ("abc", b"abc", 3, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        ("e-acute", &[0xc3, 0xa9], 1, "4a99557e4033c3539de2eb65472017cad5f9557f7a0625a09f1c3f6e2ba69c4c"),
        ("invalid bytes", &[0xff, 0xfe, 0x00], 3, "ba778c0261008c8f71ae4061ad0162ffcbe63b52c91f89f236738131d1217ec7"),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .flat_map(|(case, bytes, chars, hash)| {
            let repo = TempDir::new().unwrap();
            let source = TempDir::new().unwrap();
            let log_path = source.path().join("run.log");
            fs::write(&log_path, bytes).unwrap();
            let staged = open_store(repo.path()).unwrap().stage_log_path(&log_path).unwrap();
            let checks = [
                ("log", staged.log == LogPart { chars, hash: hash.into() }),
                ("bytes", fs::read(&staged.path).unwrap() == bytes),
                ("tmp", staged.path.parent() == Some(repo.path().join(".jin/tmp").as_path())),
                ("from", staged.from == log_path),
                ("streamed", log_part_from_path(&staged.path).unwrap() == staged.log),
            ];
            checks
                .into_iter()
                .filter(|(_, held)| !held)
                .map(move |(what, _)| format!("{case}: {what}"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn stage_log_path_of_a_log_that_cannot_be_opened_is_an_io_error_and_leaves_tmp_empty() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    let error = store.stage_log_path(&repo.path().join("no such.log")).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(fs::read_dir(repo.path().join(".jin/tmp")).unwrap().count(), 0);
}

#[test]
fn a_staged_log_of_a_dead_process_goes_at_the_next_open_store_and_a_live_one_stays() {
    let repo = TempDir::new().unwrap();
    let source = TempDir::new().unwrap();
    let log_path = source.path().join("run.log");
    fs::write(&log_path, b"abc").unwrap();
    let store = open_store(repo.path()).unwrap();
    let live = store.stage_log_path(&log_path).unwrap();
    let dead = repo.path().join(format!(".jin/tmp/{}-0.part", i32::MAX));
    fs::write(&dead, b"abc").unwrap();

    open_store(repo.path()).unwrap();

    assert!(!dead.exists());
    assert!(live.path.exists());
    let name = live.path.file_name().and_then(|name| name.to_str()).unwrap();
    assert!(name.starts_with(&format!("{}-", process::id())), "{name}");
}
