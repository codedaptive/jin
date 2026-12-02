//! `write_record`: writes one report line of fields. No unit tests: the library runs only inside a Windows process;
//! proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::lock_report::lock_report;

/// Writes `fields` joined by tabs as one line (`image`, `child` and `unseen` records).
pub fn write_record(fields: &[&str]) {
    if let Some(report) = lock_report() {
        report.write(&format!("{}\n", fields.join("\t")));
    }
}
