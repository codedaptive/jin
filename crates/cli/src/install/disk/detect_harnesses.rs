//! `detect_harnesses`: the harnesses whose folder is in HOME.
//!
//! No sibling ZUT: it reads the disk, which a unit test may not (rule 11), so the ZIT install_verb_tests.rs proves
//! it on a temporary HOME.

use std::path::Path;

use crate::install::Harness;

/// Each harness of `Harness::ALL`, in that order, whose folder (`.claude`, `.codex`, `.cursor`) is a folder in
/// `home`, following links.
pub(crate) fn detect_harnesses(home: &Path) -> Vec<Harness> {
    Harness::ALL.into_iter().filter(|harness| home.join(harness.folder()).is_dir()).collect()
}
