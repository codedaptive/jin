//! status_seams: the reads `wired_status_with` takes from the runners crate, so a test can count them.
//! No sibling test: it only declares a struct; integration/one_folder_read_tests drives it.
use std::collections::BTreeMap;
use std::path::Path;

/// What `ccjin status` reads through the runners crate: the repository's folder (`runners::read_folder`), one check's
/// covered code from that read (`runners::covered_code_in`), and one check's tool versions under a root
/// (`runners::tool_versions`).
pub(crate) struct StatusSeams<'a> {
    pub(crate) read_folder: &'a dyn Fn(&Path) -> Result<runners::FolderRead, String>,
    pub(crate) covered_code_in: &'a dyn Fn(&runners::FolderRead, &checks::Check) -> Result<runners::CoveredCode, String>,
    pub(crate) tool_versions: &'a dyn Fn(&checks::Check, &Path) -> BTreeMap<String, String>,
}
