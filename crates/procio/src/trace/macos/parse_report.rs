use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use crate::trace::macos::report_record::ReportRecord;

pub(crate) fn parse_report(bytes: &[u8]) -> (Vec<ReportRecord>, bool) {
    let mut records = Vec::new();
    let mut rest = bytes;
    while let Some((&kind, after)) = rest.split_first() {
        let Some((record, next)) = record(kind, after) else {
            break;
        };
        records.push(record);
        rest = next;
    }
    (records, rest.is_empty())
}

fn record(kind: u8, bytes: &[u8]) -> Option<(ReportRecord, &[u8])> {
    let count = match kind {
        b'S' | b'R' | b'C' | b'W' | b'T' | b'L' => 2,
        b'X' | b'B' => 3,
        b'N' | b'A' => 1,
        b'F' => 0,
        _ => return None,
    };
    let mut fields = Vec::with_capacity(count);
    let mut rest = bytes;
    for _ in 0..count {
        let end = rest.iter().position(|byte| *byte == 0)?;
        fields.push(&rest[..end]);
        rest = &rest[end + 1..];
    }
    let path = |field: &[u8]| PathBuf::from(OsStr::from_bytes(field));
    let record = match (kind, fields.as_slice()) {
        (b'B', [thread, base, read]) => ReportRecord::Named {
            thread: String::from_utf8_lossy(thread).into_owned(), base: path(base), path: path(read),
        },
        (b'A', [child]) => ReportRecord::Watched(pid(child)?),
        (b'N', [child]) => ReportRecord::NoStart(pid(child)?),
        (b'S', [ppid, exe]) => ReportRecord::Start { ppid: pid(ppid)?, exe: path(exe) },
        (b'C', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::Create },
        (b'W', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::Write },
        (b'R', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::Open },
        (b'T', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::Probe },
        (b'L', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::List },
        (b'X', [runner, program, base]) => {
            ReportRecord::Exec { pid: pid(runner)?, program: path(program), base: path(base) }
        }
        _ => ReportRecord::ExecFailed,
    };
    Some((record, rest))
}

fn pid(field: &[u8]) -> Option<u32> {
    std::str::from_utf8(field).ok()?.parse().ok()
}
