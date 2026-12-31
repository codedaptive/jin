// codechi:test zut
use crate::{BeforeRun, Recorded, Row, LIST, OUT, STAT, WT};
use std::time::{Duration, UNIX_EPOCH};

type Case<'a> = (&'a str, u64, u64, &'a [(&'a str, &'a str, &'a str)], Recorded<'a>);

#[test]
fn recorded_before_run() {
    let cases: &[Case<'_>] = &[
        ("ordinary hash", 1, 2, &[(WT, "file", "abc123")], Recorded::Hash("abc123")),
        ("hash with suffix", 1, 2, &[(WT, "file", "abc123+x")], Recorded::Hash("abc123+x")),
        ("absent", 1, 2, &[(WT, "file", "-")], Recorded::Hash("-")),
        ("no rows", 1, 2, &[], Recorded::Missing),
        ("different name", 1, 2, &[(WT, "other", "abc123")], Recorded::Missing),
        ("unchecked", 1, 2, &[(WT, "file", "unchecked")], Recorded::Uncomparable),
        ("unreadable", 1, 2, &[(WT, "file", "unreadable:permission")], Recorded::Uncomparable),
        ("unreadable prefix", 1, 2, &[(WT, "file", "unreadable:")], Recorded::Uncomparable),
        ("same hashes", 1, 2, &[(WT, "file", "abc123"), (WT, "file", "abc123")], Recorded::Hash("abc123")),
        ("different hashes", 1, 2, &[(WT, "file", "abc123"), (WT, "file", "other")], Recorded::Uncomparable),
        ("different hashes reversed", 1, 2, &[(WT, "file", "other"), (WT, "file", "abc123")], Recorded::Uncomparable),
        ("other kinds only", 1, 2, &[(OUT, "file", "abc123"), (STAT, "file", "f"), (LIST, "file", "abc123")], Recorded::Missing),
        ("other kinds do not conflict", 1, 2, &[(OUT, "file", "other"), (STAT, "file", "f"), (LIST, "file", "other"), (WT, "file", "abc123")], Recorded::Hash("abc123")),
        ("taken at start", 2, 2, &[(WT, "file", "abc123")], Recorded::Uncomparable),
        ("taken after start", 3, 2, &[(WT, "file", "abc123")], Recorded::Uncomparable),
        ("late without rows", 3, 2, &[], Recorded::Uncomparable),
    ];
    for &(label, taken, started, input, expected) in cases {
        let rows: Vec<Row> = input.iter().map(|(kind, name, hash)| Row::new(kind, *name, *hash)).collect();
        let record = BeforeRun::new(&rows, UNIX_EPOCH + Duration::from_secs(taken));
        assert_eq!(record.recorded("file", UNIX_EPOCH + Duration::from_secs(started)), expected, "{label}");
    }
}
