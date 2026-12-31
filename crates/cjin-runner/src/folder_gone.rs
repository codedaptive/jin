use read_regular::PathKind;
use std::io;

pub(crate) fn folder_gone(error: &io::Error) -> bool {
    PathKind::from(error) == PathKind::Absent
}
