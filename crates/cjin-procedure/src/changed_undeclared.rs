use crate::cases::FileKind;
use crate::scope::Changed;

pub(crate) fn changed_undeclared(kind: FileKind, file: &str, changed: Option<&Changed>) -> bool {
    kind == FileKind::Undeclared && changed.is_some_and(|set| set.files.iter().any(|path| path == file))
}
