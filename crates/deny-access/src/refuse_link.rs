use std::fs;
use std::path::Path;

use crate::did_not_take::DidNotTake;
use crate::platform;
use crate::refused::refused;
use crate::took::Took;

pub(crate) fn refuse_link(path: &Path) -> Result<(), DidNotTake> {
    match fs::symlink_metadata(path) {
        Ok(meta) if platform::is_link(&meta) => Err(refused(path, Took::Link)),
        _ => Ok(()),
    }
}
