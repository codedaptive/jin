//! `SealedCopy`: the scratch folder a sealed run runs in.

use std::path::PathBuf;

/// A folder `write_sealed_copy` made and wrote the before-read entries into. Dropping it removes `root` and what is in
/// it (`sealed_copy_drop`), so the copy lasts exactly as long as the run that holds it.
pub(crate) struct SealedCopy {
    /// The copy's top folder, a new folder under the scratch folder.
    pub(crate) root: PathBuf,
}
