use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::did_not_take::DidNotTake;
use crate::platform;
use crate::refused::refused;
use crate::took::Took;

pub(crate) fn refuse_link(path: &Path) -> Result<(), DidNotTake> {
    let bare: PathBuf = path.components().collect();
    match fs::symlink_metadata(&bare) {
        Ok(meta) if platform::is_link(&meta) => Err(refused(path, Took::Link)),
        Err(e) if e.kind() != ErrorKind::NotFound => Err(refused(path, Took::ProbeFailed(e.kind()))),
        _ => Ok(()),
    }
}
