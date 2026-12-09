//! absent_listing_failed: whether a folder read failed at listing the folder's absent paths, the one step a missing
//! jj breaks (spec s9: a jj folder whose jj is not installed cannot be read, exit 3; any other failed step is 5).

/// The start of `runners::read_folder`'s error when listing the folder's absent paths fails (runners'
/// cover/read_folder.rs); the reason crates/cli/JSON.md documents for that failure.
const ABSENT_LISTING: &str = "could not tell which paths are absent from the folder:";

/// True when `why`, an error from `runners::read_folder`, is its absent-path listing's error. `read_folder` gives its
/// errors as text only, so the step is told by this prefix, which is read_folder's own and the reason JSON.md
/// documents as interface: a change to that text in read_folder must change this. Its other steps (listing the
/// folder's files or submodules, reading the index) run git alone, so a failure there is never a missing jj.
pub(crate) fn absent_listing_failed(why: &str) -> bool {
    why.starts_with(ABSENT_LISTING)
}
