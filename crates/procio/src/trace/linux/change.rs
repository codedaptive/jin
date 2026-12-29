use std::path::PathBuf;

use super::traced_call::RenameEffect;
use crate::ReadKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Change {
    Write(PathBuf, ReadKind),
    Remove(PathBuf),
    Rename { from: PathBuf, to: PathBuf, effect: RenameEffect },
}
