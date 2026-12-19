use crate::{clear_except, FILLING};
use std::{fs, io, path::Path};

pub fn fill_marked(into: &Path, keep: &[&str], fill: impl FnOnce() -> bool) -> io::Result<bool> {
    let filling = into.join(FILLING);
    if fs::write(&filling, []).is_err() {
        return Ok(false);
    }
    if fill() && fs::remove_file(&filling).is_ok() {
        return Ok(true);
    }
    clear_except(into, keep)?;
    Ok(false)
}
