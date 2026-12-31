use std::path::PathBuf;

use super::traced_call::RenameEffect;
use crate::ReadKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Change {
    Write(PathBuf, ReadKind),
    Remove { path: PathBuf, unresolved: bool },
    Rename { from: PathBuf, to: PathBuf, unresolved_from: bool, unresolved_to: bool, effect: RenameEffect },
}
