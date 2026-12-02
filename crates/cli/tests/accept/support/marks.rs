use std::fs;

use super::World;

/// The marks file's text: the cargo shim's `cargo test ...` lines and the lines check commands appended ("" when the
/// file is missing).
pub fn marks(w: &World) -> String {
    fs::read_to_string(&w.marks).unwrap_or_default()
}
