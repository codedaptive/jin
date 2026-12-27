use std::path::PathBuf;

use super::device_name::is_device;
use super::process_report::ProcessReport;
use super::resolve_against::resolve_against;
use crate::ReadKind;

pub(crate) fn parse_report(text: &str) -> ProcessReport {
    let mut report = ProcessReport::default();
    let mut cwd = None;
    let whole_lines = text.rsplit_once('\n').map_or("", |(lines, _)| lines);
    for line in whole_lines.split('\n') {
        let mut fields = line.split('\t');
        match (fields.next(), fields.next(), fields.next()) {
            (Some("image"), Some(image), _) => report.image = Some(PathBuf::from(image)),
            (Some("cwd"), Some(folder), _) => cwd = Some(folder),
            (Some("child"), Some(pid), Some(image)) => push_process(&mut report.children, pid, image),
            (Some("unseen"), Some(pid), Some(image)) => push_process(&mut report.unseen, pid, image),
            (Some(kind), Some(named), _) => {
                if let Some(kind) = read_kind(kind) {
                    let path = resolve_against(cwd, named);
                    if !is_device(&path) {
                        report.read.entry(path).and_modify(|k| *k = (*k).max(kind)).or_insert(kind);
                    }
                }
            }
            _ => {}
        }
    }
    report
}

fn read_kind(kind: &str) -> Option<ReadKind> {
    match kind {
        "probe" => Some(ReadKind::Probe),
        "list" => Some(ReadKind::List),
        "path" => Some(ReadKind::Open),
        "write" => Some(ReadKind::Write),
        "create" => Some(ReadKind::Create),
        _ => None,
    }
}

/// Adds the process `pid` running `image` to `list`; a pid that is not a number is skipped.
fn push_process(list: &mut Vec<(u32, PathBuf)>, pid: &str, image: &str) {
    if let Ok(pid) = pid.parse() {
        list.push((pid, PathBuf::from(image)));
    }
}
