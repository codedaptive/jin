use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::trace::macos::report_record::ReportRecord;
use crate::trace::macos::resolve_read::resolve_read;
use crate::ReadKind;

pub(crate) fn parse_report(bytes: &[u8], requested: bool) -> (Vec<ReportRecord>, bool, bool) {
    let mut records = Vec::new();
    let mut rest = bytes;
    let mut complete = true;
    let mut unknown_base = false;
    while let Some((&kind, after)) = rest.split_first() {
        let Some(count) = field_count(kind) else { break };
        rest = after;
        let mut fields = Vec::with_capacity(count);
        for _ in 0..count {
            let Some(end) = rest.iter().position(|byte| *byte == 0) else {
                return (records, false, unknown_base);
            };
            fields.push(&rest[..end]);
            rest = &rest[end + 1..];
        }
        let Some(event) = record(kind, &fields, requested) else { return (records, false, unknown_base) };
        match event {
            Ok(event) => records.push(event),
            Err(error) if error.kind() == std::io::ErrorKind::InvalidData => unknown_base = true,
            Err(_) => complete = false,
        }
    }
    (records, complete && rest.is_empty(), unknown_base)
}

fn field_count(kind: u8) -> Option<usize> {
    match kind {
        b'S' => Some(2),
        b'X' | b'B' => Some(3),
        b'Y' | b'D' => Some(4),
        b'N' => Some(1),
        b'F' => Some(0),
        _ => read_kind(kind).map(|_| 2),
    }
}

fn read_kind(kind: u8) -> Option<ReadKind> {
    match kind {
        b'C' => Some(ReadKind::Create),
        b'W' => Some(ReadKind::Write),
        b'R' => Some(ReadKind::Open),
        b'T' => Some(ReadKind::Probe),
        b'L' => Some(ReadKind::List),
        _ => None,
    }
}

fn record(kind: u8, fields: &[&[u8]], requested: bool) -> Option<std::io::Result<ReportRecord>> {
    let key = |base: &[u8], name: &[u8]| resolve_read(path(base), path(name));
    Some(match (kind, fields) {
        (b'B', [thread, base, read]) => key(base, read).map(|path| ReportRecord::Named {
            thread: String::from_utf8_lossy(thread).into_owned(), path,
        }),
        (b'N', [child]) => Ok(ReportRecord::NoStart(pid(child)?)),
        (b'S', [parent, exe]) => {
            let ppid = pid(parent)?;
            key(b"", exe).map(|exe| ReportRecord::Start { ppid, exe })
        }
        (_, [base, read]) => {
            let kind = read_kind(kind)?;
            key(base, read).map(|path| ReportRecord::Read { path, kind })
        }
        (b'X', [runner, program, base]) => {
            let pid = pid(runner)?;
            key(base, program).map(|program| ReportRecord::Exec { pid, program })
        }
        (b'Y' | b'D', [runner, detail, base, asked]) => {
            tool(pid(runner)?, kind, detail, path(base), path(asked), requested)
        }
        (b'F', []) => Ok(ReportRecord::ExecFailed),
        _ => return None,
    })
}

fn tool(
    pid: u32, kind: u8, detail: &[u8], base: &Path, asked: &Path, requested: bool,
) -> std::io::Result<ReportRecord> {
    if kind == b'Y' && requested {
        return resolve_read(base, asked).map(ReportRecord::Protected);
    }
    let copy = if kind == b'D' {
        Err(String::from_utf8_lossy(detail).into_owned())
    } else if path(detail).ancestors().nth(2).is_some_and(|dir| dir.ends_with(super::tool_image::HARDENED)) {
        Ok(path(detail).to_owned())
    } else {
        return resolve_read(base, path(detail)).map(|program| ReportRecord::Exec { pid, program });
    };
    Ok(ReportRecord::Tool { pid, original: resolve_read(base, asked)?, copy })
}

fn path(field: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(field))
}

fn pid(field: &[u8]) -> Option<u32> {
    std::str::from_utf8(field).ok()?.parse().ok()
}
