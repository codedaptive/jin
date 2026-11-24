//! `impl Drop for SealedCopy`: the copy is removed when its holder is done with it.
//!
//! No sibling unit tests: dropping a copy removes a real folder, so the zone integration tests (ZITs) in
//! `tests/run_check` prove it.

use std::fs;

use super::sealed_copy::SealedCopy;

impl Drop for SealedCopy {
    /// Removes `root` and everything in it. `write_sealed_copy` makes a `SealedCopy` only over the new folder it
    /// created, so this removes what Tensile started and nothing else (spec s8). An error is dropped: a
    /// drop has no one to report it to.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
