//! `make_dirs`: a folder and its missing ancestors, each one created put on the install record.
//!
//! No sibling ZUT: it writes to the disk, which a unit test may not (rule 11), so the ZIT install_verb_tests.rs
//! proves it on a temporary HOME (a folder install made goes at uninstall, one that was there stays).

use std::fs;
use std::io;
use std::path::Path;

use crate::install::RecordEntry;

/// Creates `dir` and each missing ancestor, outermost first, and pushes `RecordEntry::Dir` for each folder it
/// created and only those: uninstall removes what install made, never a folder that was already there.
pub(crate) fn make_dirs(dir: &Path, placed: &mut Vec<RecordEntry>) -> io::Result<()> {
    let missing: Vec<&Path> = dir.ancestors().take_while(|folder| !folder.exists()).collect();
    for folder in missing.into_iter().rev() {
        fs::create_dir(folder)?;
        placed.push(RecordEntry::Dir(folder.to_path_buf()));
    }
    Ok(())
}
