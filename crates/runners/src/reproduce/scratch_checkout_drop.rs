//! `impl Drop for ScratchCheckout`: the folder is removed when its holder is done with it.
//!
//! No sibling unit tests: dropping it removes a real folder, so it is proved by `tests/run_check/reproduce.rs`.

use std::fs;
use std::io::{self, Write};

use super::scratch_checkout::ScratchCheckout;

impl Drop for ScratchCheckout {
    /// Removes `root` and everything in it. `ScratchCheckout::make` holds only a folder it created, so this removes
    /// what Tensile made and nothing else. A failure is named in one line on stderr; a drop has no caller to return
    /// it to.
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            // Not `eprintln!`: it panics when stderr is closed.
            let _ = writeln!(io::stderr(), "could not remove the scratch folder {}: {error}", self.root.display());
        }
    }
}
