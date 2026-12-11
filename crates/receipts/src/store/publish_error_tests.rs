use std::io;
use std::path::PathBuf;

use super::PublishError;

#[test]
fn a_list_mismatch_names_both_hashes() {
    let error = PublishError::ListMismatch { expected: "aaaa".into(), got: "bbbb".into() };
    assert_eq!(error.to_string(), "the receipt names the test list aaaa, but the names given hash to bbbb");
}

#[test]
fn an_io_error_keeps_its_message() {
    let error = PublishError::from(io::Error::other("disk full"));
    assert_eq!(error, PublishError::Io("disk full".into()));
    assert_eq!(error.to_string(), "cannot write the receipt: disk full");
}

#[test]
fn a_changed_log_names_its_path() {
    let error = PublishError::LogChanged { path: PathBuf::from("/runs/unit.log") };
    assert_eq!(
        error.to_string(),
        "the log /runs/unit.log changed while it was kept: its length or hash is not the one the receipt was sealed with"
    );
}

#[test]
fn a_not_settled_store_says_nothing_is_written() {
    assert_eq!(
        PublishError::NotSettled.to_string(),
        "the top jin.toml has a problem, so where receipts are kept is not settled: nothing is written"
    );
}
