use std::fs;
use std::path::{Path, PathBuf};

use crate::did_not_take::DidNotTake;
use crate::platform;
use crate::probe_error::probe_error;
use crate::refused::refused;
use crate::took::Took;

pub(crate) fn refuse_link(path: &Path) -> Result<(), DidNotTake> {
    let bare: PathBuf = path.components().collect();
    match fs::symlink_metadata(&bare) {
        Ok(meta) if platform::is_link(&meta) => Err(refused(path, Took::Link)),
        Ok(_) => Ok(()),
        Err(e) => probe_error(path, &e),
    }
}
