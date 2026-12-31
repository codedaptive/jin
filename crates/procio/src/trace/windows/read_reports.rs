use std::fs;
use std::path::Path;

use crate::trace::windows::parse_report::parse_report;
use crate::trace::windows::process_report::ProcessReport;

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
            Some((pid, parse_report(&String::from_utf8_lossy(&bytes), plain_path::key_or_named)))
        })
        .collect()
}
