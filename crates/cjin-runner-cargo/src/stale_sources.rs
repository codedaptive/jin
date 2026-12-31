use super::{compilation::Compilation, package_spec::package_spec, sources::Sources};
use cjin_rows::RowSource;
use serde_json::Value;

pub(super) fn stale_sources(meta: &Value, sources: Option<&Sources>, evaluator: &dyn RowSource)
    -> (Vec<String>, Vec<String>) {
    meta["packages"].as_array().into_iter().flatten()
        .filter(|package| !Compilation::pinned(package))
        .filter_map(package_spec)
        .partition(|spec| {
            let Some(rows) = sources.and_then(|map| map.get(spec)) else { return true };
            rows.iter().any(|row| match row.kind.as_str() {
                "folder" => cjin_rows::blob_id(evaluator.top().to_string_lossy().as_bytes()) != row.hash,
                _ => evaluator.current(row) != row.hash,
            })
        })
}

#[cfg(test)]
#[path = "stale_sources_tests.rs"]
mod tests;
