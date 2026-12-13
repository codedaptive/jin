//! Inputs of the normal library linked into a test target.

use super::rows_from_dep_info::rows_from_dep_info;
use cjin_rows::{Row, RowSource};
use std::path::Path;

/// Cargo names the archive libNAME-HASH.rlib and rustc writes NAME-HASH.d beside it.
pub(super) fn library_rows(
    message: &serde_json::Value,
    workspace: &Path,
    evaluator: &dyn RowSource,
) -> Result<Option<Vec<Row>>, String> {
    if message["reason"] != "compiler-artifact" || message["profile"]["test"] != false {
        return Ok(None);
    }
    for file in message["filenames"].as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
        let path = Path::new(file);
        if path.extension().is_none_or(|ext| ext != "rlib") {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
            let info = path.with_file_name(format!("{stem}.d"));
            return rows_from_dep_info(&info, workspace, evaluator).map(Some);
        }
    }
    Ok(None)
}

/// Only the harness uses its test-profile inputs. Keep unrelated build inputs in the shared graph.
pub(super) fn separate_profiles(build: &mut super::CargoBuild, evaluator: &dyn RowSource) -> Result<(), String> {
    let Some(name) = &build.library_target else { return Ok(()) };
    let Some(binary) = build.binaries.get(&format!("unit/{name}")) else { return Ok(()) };
    let harness = rows_from_dep_info(&binary.with_extension("d"), &build.workspace, evaluator)?;
    let sources: std::collections::BTreeSet<_> = harness.iter().chain(&build.library).collect();
    build.graph.retain(|row| !sources.contains(row));
    Ok(())
}
