use crate::cases::FileKind;
use crate::select::Selection;

pub(crate) fn changed_declared(kind: FileKind, file: &str, changed: &[String], picked: &Selection) -> Option<String> {
    (kind == FileKind::Declared && !picked.files.contains_key(file) && changed.iter().any(|f| f == file))
        .then(|| "new or changed test file".to_string())
}
