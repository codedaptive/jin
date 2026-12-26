use crate::PathKind;
use std::io::{Error, ErrorKind};

impl From<&Error> for PathKind {
    fn from(error: &Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound | ErrorKind::NotADirectory => PathKind::Absent,
            _ => PathKind::Unreadable,
        }
    }
}

#[cfg(all(test, unix))]
#[path = "path_kind_from_error_tests.rs"]
mod path_kind_from_error_tests;
