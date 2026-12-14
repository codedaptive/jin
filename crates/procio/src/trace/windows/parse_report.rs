//! `parse_report`: read one process's report file, as the tracer's library writes it.

use std::path::PathBuf;

use super::process_report::ProcessReport;
use super::resolve_against::resolve_against;

/// The report in `text`: one record per line, each ending in `\n`, fields split by one tab: `image\t<program>`,
/// `cwd\t<folder>`, `path\t<path as named>`, `child\t<pid>\t<program>` and `unseen\t<pid>\t<program>`. A `path` is
/// resolved against the last `cwd` line before it. A line of an unknown kind, with too few fields or a bad pid is
/// skipped, and so is a last line without its `\n`: the process was ended while writing it, so it may be cut short.
pub(crate) fn parse_report(text: &str) -> ProcessReport {
    let mut report = ProcessReport::default();
    let mut cwd = None;
    let whole_lines = text.rsplit_once('\n').map_or("", |(lines, _)| lines);
    for line in whole_lines.split('\n') {
        let mut fields = line.split('\t');
        match (fields.next(), fields.next(), fields.next()) {
            (Some("image"), Some(image), _) => report.image = Some(PathBuf::from(image)),
            (Some("cwd"), Some(folder), _) => cwd = Some(folder),
            (Some(kind @ ("create" | "write")), Some(named), _) => {
                let path = resolve_against(cwd, named);
                let access = if kind == "create" { crate::ReadKind::Create } else { crate::ReadKind::Write };
                report.writes.entry(path.clone()).and_modify(|k| *k = (*k).max(access)).or_insert(access);
                report.read.insert(path);
            }
            (Some("path"), Some(named), _) => {
                report.read.insert(resolve_against(cwd, named));
            }
            (Some("child"), Some(pid), Some(image)) => push_process(&mut report.children, pid, image),
            (Some("unseen"), Some(pid), Some(image)) => push_process(&mut report.unseen, pid, image),
            _ => {}
        }
    }
    report
}

/// Adds the process `pid` running `image` to `list`; a pid that is not a number is skipped.
fn push_process(list: &mut Vec<(u32, PathBuf)>, pid: &str, image: &str) {
    if let Ok(pid) = pid.parse() {
        list.push((pid, PathBuf::from(image)));
    }
}
