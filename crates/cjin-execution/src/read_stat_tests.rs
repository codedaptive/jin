use super::failed;
use crate::stat::Stat;
use std::io::{self, ErrorKind};

#[test]
fn maps_stat_errors() {
    let rows = [
        ("not found", ErrorKind::NotFound, Stat::Gone),
        ("permission denied", ErrorKind::PermissionDenied, Stat::Unreadable),
        ("not a directory", ErrorKind::NotADirectory, Stat::Gone),
    ];
    for (label, kind, expected) in rows {
        assert_eq!(failed(&io::Error::from(kind)), expected, "{label}");
    }
}
