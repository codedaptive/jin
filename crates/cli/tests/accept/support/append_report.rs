use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Where the report goes when $ACCEPT_REPORT is not set: the workspace's target/accept/report.txt.
const DEFAULT_REPORT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/accept/report.txt");

/// Appends `line` to the acceptance report ($ACCEPT_REPORT, else DEFAULT_REPORT) and writes it to stderr directly, so
/// libtest's capture does not hide it.
pub fn append_report(line: &str) {
    let path = env::var_os("ACCEPT_REPORT").map_or_else(|| PathBuf::from(DEFAULT_REPORT), PathBuf::from);
    append_report_to(&path, line);
}

/// Appends `line` and a newline to the report at `path`, making its folder, and writes the same to stderr.
pub(super) fn append_report_to(path: &Path, line: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("make {}: {e}", parent.display()));
    }
    let mut report = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap_or_else(|e| panic!("open {}: {e}", path.display()));
    writeln!(report, "{line}").unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
    let _ = writeln!(io::stderr(), "{line}");
}
