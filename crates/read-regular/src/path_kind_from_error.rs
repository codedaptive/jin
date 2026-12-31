use crate::PathKind;
use std::io::{Error, ErrorKind};

impl From<&Error> for PathKind {
    fn from(error: &Error) -> Self {
        kind_of(error.kind(), error.raw_os_error(), cfg!(windows))
    }
}

fn kind_of(kind: ErrorKind, code: Option<i32>, windows: bool) -> PathKind {
    match (kind, code) {
        (ErrorKind::NotFound | ErrorKind::NotADirectory, _) => PathKind::Absent,
        (_, Some(123)) if windows => PathKind::Absent,
        _ => PathKind::Unreadable,
    }
}

#[cfg(all(test, unix))]
#[path = "path_kind_from_error_tests.rs"]
mod path_kind_from_error_tests;
