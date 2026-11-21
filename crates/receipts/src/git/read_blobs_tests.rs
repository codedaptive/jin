use tempfile::tempdir;

use super::read_blobs;
use super::test_repo::repo_with;
use crate::entries::EntriesError;

// The blob ids git gives "hello\n" and "a\nb\n" (SHA-1 of "blob <size>\0<bytes>").
const HELLO: &str = "ce013625030ba8dba906f756967f9e9ca394464a";
const AB: &str = "422c2b7ab3b3c668038da977e4e93a5fc623169c";

#[test]
fn reads_each_blob_in_the_order_asked() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("h.txt", "hello\n"), ("ab.txt", "a\nb\n")]);
    let blobs = read_blobs(dir.path(), &[AB.to_owned(), HELLO.to_owned(), AB.to_owned()]).unwrap();
    assert_eq!(blobs, vec![b"a\nb\n".to_vec(), b"hello\n".to_vec(), b"a\nb\n".to_vec()]);
}

#[test]
fn no_ids_reads_nothing_and_needs_no_repository() {
    let dir = tempdir().unwrap();
    assert_eq!(read_blobs(&dir.path().join("not-a-repo"), &[]).unwrap(), Vec::<Vec<u8>>::new());
}

#[test]
fn a_missing_object_is_bad_output() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("h.txt", "hello\n")]);
    let missing = "0000000000000000000000000000000000000001".to_owned();
    assert!(matches!(read_blobs(dir.path(), &[missing]), Err(EntriesError::BadOutput(_))));
}
