use cjin_rows::{ABSENT, UNREADABLE};
use read_regular::PathKind;

pub(super) fn error_state(error: &std::io::Error) -> String {
    match PathKind::from(error) {
        PathKind::Absent => ABSENT.to_owned(),
        _ => UNREADABLE.to_owned(),
    }
}

#[cfg(test)]
#[path = "error_state_tests.rs"]
mod error_state_tests;
