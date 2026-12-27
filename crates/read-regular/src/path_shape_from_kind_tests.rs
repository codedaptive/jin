// codechi:test zut
use crate::{PathKind, PathShape};

#[test]
fn kind_maps_to_shape() {
    let rows = [
        ("readable file", PathKind::Regular { readable: true }, PathShape::Regular),
        ("denied file", PathKind::Regular { readable: false }, PathShape::Regular),
        ("directory", PathKind::Directory, PathShape::Directory),
        ("special", PathKind::Special, PathShape::Special),
        ("absent", PathKind::Absent, PathShape::Absent),
        ("unreadable", PathKind::Unreadable, PathShape::Unreadable),
    ];
    let failures: Vec<_> = rows.into_iter()
        .map(|(name, kind, expected)| (name, PathShape::from(kind), expected))
        .filter(|(_, actual, expected)| actual != expected)
        .map(|(name, actual, expected)| format!("{name}: expected {expected:?}, got {actual:?}"))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
