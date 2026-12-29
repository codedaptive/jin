use super::missing::missing;
use std::path::{Path, PathBuf};

pub(super) fn entry_forms(path: &Path) -> Vec<PathBuf> {
    [plain_path::canonical_or_named(path, missing).0, plain_path::key_or_named(path, missing).0].into()
}
