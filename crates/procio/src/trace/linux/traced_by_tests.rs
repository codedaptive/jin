// codechi:test zut
use std::io::{self, ErrorKind};

use super::traced_by::traced_by;

#[test]
fn traced_by_matches_the_complete_tracer_pid() {
    let rows: [(&str, &[u8], &str, bool); 5] = [
        ("matching tracer", b"Name:\tsh\nState:\tt (tracing stop)\nTracerPid:\t4242\nUid:\t1000\n", "4242", true),
        ("other tracer", b"Name:\tsh\nState:\tS (sleeping)\nTracerPid:\t4242\nUid:\t1000\n", "1234", false),
        ("not traced", b"Name:\tsh\nState:\tS (sleeping)\nTracerPid:\t0\nUid:\t1000\n", "4242", false),
        ("no tracer line", b"Name:\tsh\nState:\tS (sleeping)\nUid:\t1000\n", "4242", false),
        ("prefix only", b"Name:\tsh\nState:\tt (tracing stop)\nTracerPid:\t42420\nUid:\t1000\n", "4242", false),
    ];
    let mut cases: Vec<(&str, io::Result<(String, Vec<u8>)>, Option<bool>)> = rows
        .into_iter()
        .map(|(name, bytes, tid, expected)| (name, Ok((tid.to_owned(), bytes.to_vec())), Some(expected)))
        .collect();
    cases.extend([
        ("permission denied", Err(ErrorKind::PermissionDenied.into()), None),
        ("not found", Err(ErrorKind::NotFound.into()), None),
    ]);
    for (name, status, expected) in cases {
        assert_eq!(traced_by(status), expected, "{name}");
    }
}
