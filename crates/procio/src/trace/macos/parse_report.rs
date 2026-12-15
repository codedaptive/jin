//! `parse_report`: the records of one tracer report file.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use crate::trace::macos::report_record::ReportRecord;
use crate::trace::macos::resolve_read::resolve_read;

/// Returns the readable prefix and whether it covers every byte. A run without tool copies
/// sees the requested program or script as protected when another layer substituted a copy.
pub(crate) fn parse_report(bytes: &[u8], requested: bool) -> (Vec<ReportRecord>, bool) {
    let mut records = Vec::new();
    let mut rest = bytes;
    while let Some((&kind, after)) = rest.split_first() {
        let Some((record, next)) = record(kind, after, requested) else {
            break;
        };
        records.push(record);
        rest = next;
    }
    (records, rest.is_empty())
}

/// The record of kind `kind` whose fields start `bytes`, and the bytes after it.
fn record(kind: u8, bytes: &[u8], requested: bool) -> Option<(ReportRecord, &[u8])> {
    let count = match kind {
        b'S' | b'R' | b'C' | b'W' | b'T' | b'L' => 2,
        b'X' | b'B' => 3,
        b'Y' | b'D' => 4,
        b'N' => 1,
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
        (b'N', [child]) => ReportRecord::NoStart(pid(child)?),
        (b'S', [ppid, exe]) => ReportRecord::Start { ppid: pid(ppid)?, exe: path(exe) },
        (b'C', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::Create },
        (b'W', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::Write },
        (b'R', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::Open },
        (b'T', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::Probe },
        (b'L', [base, read]) => ReportRecord::Read { base: path(base), path: path(read), kind: crate::ReadKind::List },
        (b'Y', [runner, _, base, asked]) if requested => {
            pid(runner)?;
            ReportRecord::Protected(resolve_read(&path(base), &path(asked)))
        }
        (b'D', [runner, reason, base, asked]) => ReportRecord::Tool {
            pid: pid(runner)?,
            original: resolve_read(&path(base), &path(asked)),
            copy: Err(String::from_utf8_lossy(reason).into_owned()),
        },
        (b'Y', [runner, program, base, asked])
            if path(program).ancestors().nth(2).is_some_and(|dir| dir.ends_with(super::tool_image::HARDENED)) =>
        {
            ReportRecord::Tool {
                pid: pid(runner)?,
                original: resolve_read(&path(base), &path(asked)),
                copy: Ok(path(program)),
            }
        }
        (b'X' | b'Y', [runner, program, base, ..]) => {
            ReportRecord::Exec { pid: pid(runner)?, program: path(program), base: path(base) }
        }
        _ => ReportRecord::ExecFailed,
    };
    Some((record, rest))
}

/// A decimal pid field.
fn pid(field: &[u8]) -> Option<u32> {
    std::str::from_utf8(field).ok()?.parse().ok()
}
