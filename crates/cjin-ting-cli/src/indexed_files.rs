//! Files Ting's index holds symbols for (`ccting files --json`), used by `cjin init` to avoid querying unindexed files.
use crate::CliTing;
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FilesReport {
    #[serde(default)]
    files: Vec<FileEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileEntry {
    path: String,
    #[serde(default)]
    node_count: u64,
}

impl CliTing {
    /// Indexed repository-relative paths with at least one symbol node (`nodeCount > 0`), or `None` if Ting does not
    /// answer `files --json`. A file absent here has no symbol in Ting's graph and can have no dependents.
    pub fn indexed_symbol_files(&self) -> Option<BTreeSet<String>> {
        let out = self.run(&["files", "--json", "-p"], None).ok()?;
        let report: FilesReport = serde_json::from_str(&out).ok()?;
        Some(report.files.into_iter().filter(|f| f.node_count > 0).map(|f| f.path).collect())
    }
}
