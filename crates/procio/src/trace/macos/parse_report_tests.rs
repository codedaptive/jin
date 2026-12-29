// codechi:test zut
use std::path::PathBuf;

use crate::trace::macos::parse_report::parse_report;
use crate::trace::macos::report_record::ReportRecord;

fn start(ppid: u32, exe: &str) -> ReportRecord {
    ReportRecord::Start { ppid, exe: PathBuf::from(exe) }
}

fn read(path: &str) -> ReportRecord {
    ReportRecord::Read { path: PathBuf::from(path), kind: crate::ReadKind::Open }
}

fn exec(pid: u32, program: &str) -> ReportRecord {
    ReportRecord::Exec { pid, program: PathBuf::from(program) }
}

#[test]
fn parse_report_reads_each_kind_and_stops_at_a_bad_record() {
    for (name, bytes, expected) in [
        ("empty file", &b""[..], vec![]),
        ("start", b"S123\0/w/tool\0", vec![start(123, "/w/tool")]),
        ("relative read", b"R/w\0a.txt\0", vec![read("/w/a.txt")]),
        ("thread read retains missing parent", b"Bworker\0/w\0missing/../file\0", vec![
            ReportRecord::Named { thread: "worker".into(), path: "/w/missing/../file".into() },
        ]),
        ("absolute read", b"R\0/jin-fixture/hosts\0", vec![read("/jin-fixture/hosts")]),
        ("exec", b"X42\0tool\0/w\0", vec![exec(42, "/w/tool")]),
        ("exec failed", b"F", vec![ReportRecord::ExecFailed]),
        (
            "a process that execs appends a second start",
            b"S1\0/w/a\0X7\0/w/b\0\0S1\0/w/b\0",
            vec![start(1, "/w/a"), exec(7, "/w/b"), start(1, "/w/b")],
        ),
        ("a record cut short at the end is dropped", b"S1\0/w/a\0R/w\0a.t", vec![start(1, "/w/a")]),
        ("a kind byte alone at the end is dropped", b"S1\0/w/a\0X", vec![start(1, "/w/a")]),
        ("an unknown kind stops parsing", b"S1\0/w/a\0Qq\0R\0/f\0", vec![start(1, "/w/a")]),
        ("a pid that is not decimal stops parsing", b"S1\0/w/a\0Xab\0/w/b\0\0F", vec![start(1, "/w/a")]),
    ] {
        assert_eq!(parse_report(bytes, false).0, expected, "{name}");
    }
}

#[test]
fn parse_report_tells_an_unknown_base_from_a_damaged_report() {
    for (name, bytes, expected) in [
        ("whole report", &b"S1\0/w/a\0R/w\0f\0"[..], (true, false)),
        ("cut short", b"S1\0/w/a\0R/w\0f", (false, false)),
        ("unknown base exec", b"S1\0/w/a\0X7\0tool\0\0", (true, true)),
        ("unknown base failed copy", b"S1\0/w/a\0D7\0cannot sign\0\0tool\0", (true, true)),
        ("unknown base then cut short", b"R\0a.txt\0R/w\0f", (false, true)),
    ] {
        let (_, complete, unknown_base) = parse_report(bytes, false);
        assert_eq!((complete, unknown_base), expected, "{name}");
    }
    let (records, ..) = parse_report(b"R\0a.txt\0R/w\0b.txt\0", false);
    assert_eq!(records, vec![read("/w/b.txt")], "the records after an unknown base are kept");
}
