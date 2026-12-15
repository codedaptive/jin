//! Python records finder probes here even when the interpreter never calls stat.
use cjin_execution::TraceInputs;
use cjin_rows::{LIST, STAT};
use std::path::Path;

/// Adds the scan records to the trace and the reports. Without the final record the test may be missing shadow
/// candidates, so the whole run is rejected.
pub(super) fn read(
    path: &Path, trace: TraceInputs<'_>, reports: &mut super::results::Reports, ctx: &super::Execution<'_>,
) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read pytest scans: {e}"))?;
    let _ = std::fs::remove_file(path);
    let incomplete = "incomplete pytest scans";
    let text = std::str::from_utf8(&bytes).map_err(|_| incomplete)?;
    let body = text.strip_suffix("done\0").filter(|b| b.is_empty() || b.ends_with('\0')).ok_or(incomplete)?;
    for record in body.split_terminator('\0') {
        let (kind, name) = record.split_at_checked(1).ok_or(incomplete)?;
        if kind == "E" {
            super::session_rows(ctx, name, trace.rows)?;
            continue;
        }
        if kind == "P" {
            *reports = serde_json::from_str(name).map_err(|_| incomplete)?;
            continue;
        }
        let path = Path::new(name);
        if !path.is_absolute() {
            return Err(incomplete.into());
        }
        match kind {
            "S" | "T" => {
                if trace.reads.insert(path.into()) {
                    trace.kinds.insert(path.into(), STAT);
                    if kind == "S" {
                        trace.shared.insert(path.into());
                    }
                }
            }
            "L" => {
                if let Some(kind) = trace.kinds.get_mut(path) {
                    if *kind == LIST {
                        *kind = STAT;
                    }
                }
            }
            _ => return Err(incomplete.into()),
        }
    }
    Ok(())
}
