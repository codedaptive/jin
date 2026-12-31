use read_regular::PathKind;
use std::io;
use std::path::Path;

use crate::did_not_take::DidNotTake;
use crate::refused::refused;
use crate::took::Took;

pub(crate) fn probe_error(path: &Path, error: &io::Error) -> Result<(), DidNotTake> {
    if PathKind::from(error) == PathKind::Absent {
        return Ok(());
    }
    Err(refused(path, Took::ProbeFailed(error.kind())))
}
