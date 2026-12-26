use cjin_rows::{ABSENT, UNREADABLE};
use std::io::ErrorKind;

pub(super) fn error_state(error: &std::io::Error) -> String {
    match error.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => ABSENT.to_owned(),
        _ => UNREADABLE.to_owned(),
    }
}

#[cfg(test)]
#[path = "error_state_tests.rs"]
mod error_state_tests;
