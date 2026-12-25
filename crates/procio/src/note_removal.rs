use std::io;
use std::path::Path;

use crate::is_gone::is_gone;
use crate::removals::REMOVALS;

pub fn note_removal(path: &Path, result: io::Result<()>) -> bool {
    let Err(error) = result else { return true };
    if is_gone(path, &error) {
        return true;
    }
    let line = format!("could not remove {}: {error}", path.display());
    REMOVALS.lock().unwrap_or_else(|e| e.into_inner()).push(line);
    false
}
