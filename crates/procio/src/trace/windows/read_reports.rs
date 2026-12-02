//! `read_reports`: read and parse every per-process report the tracer's library wrote.
//!
//! No sibling unit tests: it reads a real folder, which a unit test may not. Parsing one report (`parse_report`) has
//! its own; it is proved on Windows through the traced run by `tests/trace_windows.rs`.

use std::fs;
use std::path::Path;

use crate::trace::windows::parse_report::parse_report;
use crate::trace::windows::process_report::ProcessReport;

/// Each `<pid>.jtr` file in `folder`, parsed (its bytes read as UTF-8, a bad sequence replaced), with the pid its
/// name gives. Every other entry is skipped, as is a report that cannot be read; a folder that cannot be listed
/// gives none. The order is the folder's listing order.
pub(crate) fn read_reports(folder: &Path) -> Vec<(u32, ProcessReport)> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != "jtr" {
                return None;
            }
            let pid = path.file_stem()?.to_str()?.parse::<u32>().ok()?;
            let bytes = fs::read(&path).ok()?;
            Some((pid, parse_report(&String::from_utf8_lossy(&bytes))))
        })
        .collect()
}
