//! Python records finder probes here even when the interpreter never calls stat.
use cjin_execution::TraceInputs;
use cjin_rows::{Row, ABSENT, DIRECTORY, LIST, STAT, WT};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Without the final record the test may be missing shadow candidates. Reject the whole run.
pub(super) fn read(
    path: &Path, trace: TraceInputs<'_>, reports: &mut super::results::Reports, ctx: &super::Execution<'_>,
) -> Result<Vec<(String, String)>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read pytest scans: {e}"))?;
    let _ = std::fs::remove_file(path);
    let incomplete = "incomplete pytest scans";
    let text = std::str::from_utf8(&bytes).map_err(|_| incomplete)?;
    let mut records = text.strip_suffix("\0done\0").ok_or(incomplete)?.split('\0');
    let imports = serde_json::from_str(records.next().ok_or(incomplete)?).map_err(|_| incomplete)?;
    for record in records {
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
    Ok(imports)
}

/// Keep edges between registered worktree files outside excluded folders and virtual environments.
pub(super) fn registered(
    rows: &[Row],
    imports: Vec<(String, String)>,
    top: &Path,
    outside: &[String],
) -> Vec<(String, String)> {
    let excluded: Vec<_> = outside.iter().map(|dir| top.join(dir)).collect();
    let mut environments = HashMap::new();
    let mut files = HashSet::new();
    for row in rows {
        if row.kind != WT || row.hash == DIRECTORY || row.hash == ABSENT {
            continue;
        }
        let path = top.join(&row.name);
        if excluded.iter().any(|dir| path.starts_with(dir)) {
            continue;
        }
        let mut parents = path.ancestors().skip(1).take_while(|dir| *dir != top);
        if !parents.any(|dir| *environments.entry(dir.to_owned()).or_insert_with(|| dir.join("pyvenv.cfg").is_file())) {
            files.insert(row.name.as_str());
        }
    }
    imports.into_iter().filter(|(from, to)| files.contains(from.as_str()) && files.contains(to.as_str())).collect()
}
