//! `list_gitlinks`: the declared submodules of a folder and the commits they pin.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::collections::BTreeMap;
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

/// The path of every gitlink (a declared submodule) in the index of the repository at `repo_root`, relative to
/// its top, the same form `list_folder` lists them in, with the commit the index pins it at, as
/// `nested_repository_pins` gives them.
pub(crate) fn list_gitlinks(repo_root: &Path) -> Result<BTreeMap<String, String>, String> {
    let pins = GitVcs::default().nested_repository_pins(repo_root).map_err(|err| err.to_string())?;
    Ok(pins.into_iter().map(|pin| (pin.path, pin.revision.0)).collect())
}
