use std::path::PathBuf;

use crate::trace::linux::change::Change;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Recorded {
    Read(PathBuf, bool),
    Change(Change),
}
