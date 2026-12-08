use super::{is_racy, FileStamp};

fn stamp(mtime_ns: i128, ctime_ns: i128) -> FileStamp {
    FileStamp { size: 1, mtime_ns, ctime_ns, dev: 1, ino: 1 }
}

#[test]
fn is_racy_when_a_time_is_at_or_after_the_build_time_or_the_build_time_is_unknown() {
    // Each row: case, mtime, ctime, build time, racy.
    let rows = [
        ("both before", 900, 950, Some(1000), false),
        ("mtime at", 1000, 950, Some(1000), true),
        ("ctime at", 900, 1000, Some(1000), true),
        ("mtime after", 1001, 900, Some(1000), true),
        ("ctime after", 900, 1500, Some(1000), true),
        ("unknown build time", 1, 1, None, true),
    ];
    for (case, mtime, ctime, built_at, racy) in rows {
        assert_eq!(is_racy(&stamp(mtime, ctime), built_at), racy, "{case}");
    }
}
