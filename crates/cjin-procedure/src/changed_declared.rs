use crate::cases::FileKind;
use crate::selection::Selection;

pub(crate) fn changed_declared(kind: FileKind, file: &str, changed: &[String], picked: &Selection) -> Option<String> {
    (kind == FileKind::Declared && !picked.files.contains_key(file) && changed.iter().any(|f| f == file))
        .then(|| crate::changed_test_file::CHANGED_TEST_FILE.to_string())
}
