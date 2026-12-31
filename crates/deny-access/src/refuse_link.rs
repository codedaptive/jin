use read_regular::PathKind;
use std::fs;
use std::path::Path;

use crate::did_not_take::DidNotTake;
use crate::platform;
use crate::probe_error::probe_error;
use crate::refused::refused;
use crate::took::Took;

pub(crate) fn refuse_link(path: &Path) -> Result<(), DidNotTake> {
    let bare = path.components().as_path();
    let key = plain_path::key(bare, |e| PathKind::from(e) == PathKind::Absent);
    match key.and_then(fs::symlink_metadata) {
        Ok(meta) if platform::is_link(&meta) => Err(refused(path, Took::Link)),
        Ok(_) => Ok(()),
        Err(e) => probe_error(path, &e),
    }
}
