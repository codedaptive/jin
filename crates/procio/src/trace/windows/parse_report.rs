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
            (Some("named"), Some(thread), path) => {
                if let Some(path) = path.filter(|p| !p.is_empty()).and_then(|p| read_path(cwd, p)) {
                    report.named.entry(thread.to_owned()).or_default().insert(path);
                }
            }
            (Some(kind), Some(named), _) => {
                let Some(kind) = read_kind(kind) else { continue };
                if let Some(path) = read_path(cwd, named) {
                    report.read.entry(path).and_modify(|k| *k = (*k).max(kind)).or_insert(kind);
                }
            }
            _ => {}
        }
    }
    report
}

fn read_path(cwd: Option<&str>, named: &str) -> Option<PathBuf> {
    let path = resolve_against(cwd, named);
    (!is_device(&path)).then_some(path)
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
