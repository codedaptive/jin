use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::trace::macos::report_record::ReportRecord;
use crate::trace::macos::resolve_read::resolve_read;
use crate::{ReadKind, UnseenWhy};

pub(crate) fn parse_report(bytes: &[u8], requested: bool) -> (Vec<ReportRecord>, bool, bool) {
    let mut records = Vec::new();
    let mut rest = bytes;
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
        match record(&mut records, kind, &fields, requested) {
            Ok(()) => {}
            Err(UnseenWhy::UnknownBase) => unknown_base = true,
            Err(_) => return (records, false, unknown_base),
        }
    }
    (records, rest.is_empty(), unknown_base)
}

fn field_count(kind: u8) -> Option<usize> {
    match kind {
        b'S' | b'U' => Some(2),
        b'X' | b'B' => Some(3),
        b'Y' | b'D' | b'M' => Some(4),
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

fn record(records: &mut Vec<ReportRecord>, kind: u8, fields: &[&[u8]], requested: bool) -> Result<(), UnseenWhy> {
    match (kind, fields) {
        (b'B', [thread, base, read]) => observed(records, path(base), path(read), ReadKind::Probe, |path| {
            ReportRecord::Named { thread: String::from_utf8_lossy(thread).into_owned(), path }
        })?,
        (b'N', [child]) => records.push(ReportRecord::NoStart(pid(child)?)),
        (b'S', [parent, exe]) => {
            let ppid = pid(parent)?;
            observed(records, Path::new(""), path(exe), ReadKind::Open, |exe| ReportRecord::Start { ppid, exe })?;
        }
        (b'U', [base, name]) => {
            let (path, unresolved) = resolve_read(path(base), path(name))?;
            records.push(ReportRecord::Remove { path, unresolved });
        }
        (b'M', [from_base, from, to_base, to]) => {
            let (from, unresolved_from) = resolve_read(path(from_base), path(from))?;
            let (to, unresolved_to) = resolve_read(path(to_base), path(to))?;
            records.push(ReportRecord::Rename { from, to, unresolved_from, unresolved_to });
        }
        (_, [base, read]) => {
            let kind = read_kind(kind).ok_or(UnseenWhy::ReadLost)?;
            let (path, unresolved) = resolve_read(path(base), path(read))?;
            records.push(ReportRecord::Read { path, kind, unresolved });
        }
        (b'X', [runner, program, base]) => {
            let pid = pid(runner)?;
            observed(records, path(base), path(program), ReadKind::Open, |program| ReportRecord::Exec { pid, program })?;
        }
        (b'Y' | b'D', [runner, detail, base, asked]) => {
            tool(records, pid(runner)?, kind, detail, path(base), path(asked), requested)?;
        }
        (b'F', []) => records.push(ReportRecord::ExecFailed),
        _ => return Err(UnseenWhy::ReadLost),
    }
    Ok(())
}

fn observed(
    records: &mut Vec<ReportRecord>, base: &Path, name: &Path, kind: ReadKind,
    event: impl FnOnce(std::path::PathBuf) -> ReportRecord,
) -> Result<(), UnseenWhy> {
    let (path, unresolved) = resolve_read(base, name)?;
    if unresolved {
        records.push(event(path.clone()));
        records.push(ReportRecord::Read { path, kind, unresolved });
    } else {
        records.push(event(path));
    }
    Ok(())
}

fn tool(
    records: &mut Vec<ReportRecord>, pid: u32, kind: u8, detail: &[u8], base: &Path, asked: &Path, requested: bool,
) -> Result<(), UnseenWhy> {
    if kind == b'Y' && requested {
        return observed(records, base, asked, ReadKind::Open, ReportRecord::Protected);
    }
    let copy = if kind == b'D' {
        Err(String::from_utf8_lossy(detail).into_owned())
    } else if path(detail).ancestors().nth(2).is_some_and(|dir| dir.ends_with(super::tool_image::HARDENED)) {
        Ok(path(detail).to_owned())
    } else {
        return observed(records, base, path(detail), ReadKind::Open, |program| ReportRecord::Exec { pid, program });
    };
    observed(records, base, asked, ReadKind::Open, |original| ReportRecord::Tool { pid, original, copy })
}

fn path(field: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(field))
}

fn pid(field: &[u8]) -> Result<u32, UnseenWhy> {
    std::str::from_utf8(field).ok().and_then(|text| text.parse().ok()).ok_or(UnseenWhy::ReadLost)
}
