use crate::parse_not_yet::parse_not_yet;
use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::path::Path;

pub(crate) fn build_note(stdout: &str, top: &Path, command: &str) -> Result<Option<NotYetWhy>, TingError> {
    match parse_not_yet(stdout, top, command) {
        Ok(note) => Ok(note.map(|(why, _)| why)),
        Err(NotReady::NoIndex) => Err(TingError::NoIndex(top.to_path_buf())),
        Err(NotReady::Failed(message)) => Err(TingError::Other(message)),
        Err(reason) => Err(TingError::NotReady(reason)),
    }
}
