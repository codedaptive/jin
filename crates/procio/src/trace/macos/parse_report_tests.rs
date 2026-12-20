// codechi:test zut
use std::path::PathBuf;

use crate::trace::macos::parse_report::parse_report;
use crate::trace::macos::report_record::ReportRecord;

fn start(ppid: u32, exe: &str) -> ReportRecord {
    ReportRecord::Start { ppid, exe: PathBuf::from(exe) }
}

fn read(base: &str, path: &str) -> ReportRecord {
    ReportRecord::Read { base: PathBuf::from(base), path: PathBuf::from(path), kind: crate::ReadKind::Open }
}

fn exec(pid: u32, program: &str, base: &str) -> ReportRecord {
    ReportRecord::Exec { pid, program: PathBuf::from(program), base: PathBuf::from(base) }
}

#[test]
fn parse_report_reads_each_kind_and_stops_at_a_bad_record() {
    for (name, bytes, expected) in [
        ("empty file", &b""[..], vec![]),
        ("start", b"S123\0/w/tool\0", vec![start(123, "/w/tool")]),
        ("relative read", b"R/w\0a.txt\0", vec![read("/w", "a.txt")]),
        ("absolute read", b"R\0/etc/hosts\0", vec![read("", "/etc/hosts")]),
        ("exec", b"X42\0tool\0/w\0", vec![exec(42, "tool", "/w")]),
        ("missing start", b"N42\0", vec![ReportRecord::NoStart(42)]),
        ("arguments only", b"O", vec![ReportRecord::ArgumentsOnly]),
        ("exec failed", b"F", vec![ReportRecord::ExecFailed]),
        (
            "a process that execs appends a second start",
            b"S1\0/w/a\0X7\0/w/b\0\0S1\0/w/b\0",
            vec![start(1, "/w/a"), exec(7, "/w/b", ""), start(1, "/w/b")],
        ),
        ("a record cut short at the end is dropped", b"S1\0/w/a\0R/w\0a.t", vec![start(1, "/w/a")]),
        ("a kind byte alone at the end is dropped", b"S1\0/w/a\0X", vec![start(1, "/w/a")]),
        ("an unknown kind stops parsing", b"S1\0/w/a\0Qq\0R\0/f\0", vec![start(1, "/w/a")]),
        ("a pid that is not decimal stops parsing", b"S1\0/w/a\0Xab\0/w/b\0\0F", vec![start(1, "/w/a")]),
    ] {
        assert_eq!(parse_report(bytes).0, expected, "{name}");
    }
}
