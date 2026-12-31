use std::io;
use std::path::Path;

use crate::is_gone::is_gone;
use crate::note_line::note_line;

pub fn note_removal(path: &Path, result: io::Result<()>) -> bool {
    let Err(error) = result else { return true };
    if is_gone(path, &error) {
        return true;
    }
    note_line(format!("could not remove {}: {error}", path.display()));
    false
}
