//! status_seams: the reads `wired_status_with` takes from the runners and receipts crates, so a test can count them.
//! No sibling test: it only declares a struct; integration/one_folder_read_tests drives it.
use std::collections::BTreeMap;
use std::path::Path;

/// What `ccjin status` reads through the runners and receipts crates: the repository's folder
/// (`runners::read_folder_typed`), the digest of one entry of that read (`receipts::entry_digest`), and one check's
/// tool versions under a root (`runners::tool_versions`).
pub(crate) struct StatusSeams<'a> {
    pub(crate) read_folder: &'a dyn Fn(&Path) -> Result<runners::FolderRead, runners::ReadError>,
    pub(crate) entry_digest: &'a dyn Fn(&receipts::CoverEntry) -> String,
    pub(crate) tool_versions: &'a dyn Fn(&checks::Check, &Path) -> BTreeMap<String, String>,
}
