use cjin_rows::{ABSENT, UNREADABLE};

pub(super) fn error_state(error: &std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::PermissionDenied { UNREADABLE } else { ABSENT }.to_owned()
}

#[cfg(test)]
#[path = "error_state_tests.rs"]
mod error_state_tests;
