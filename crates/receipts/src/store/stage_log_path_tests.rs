use std::fs;
use std::process;

use tempfile::TempDir;

use crate::receipt::LogPart;

use super::open_store;

#[test]
fn stage_log_path_copies_the_log_into_tmp_with_the_log_part_of_its_bytes() {
    let repo = TempDir::new().unwrap();
    let source = TempDir::new().unwrap();
    let log_path = source.path().join("run.log");
    fs::write(&log_path, b"abc").unwrap();
    let store = open_store(repo.path()).unwrap();

    let staged = store.stage_log_path(&log_path).unwrap();

    let expected =
        LogPart { chars: 3, hash: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into() };
    assert_eq!(staged.log, expected);
    assert_eq!(staged.path.parent(), Some(repo.path().join(".jin/tmp").as_path()));
    assert_eq!(fs::read(&staged.path).unwrap(), b"abc");
    assert_eq!(staged.from, log_path);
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
