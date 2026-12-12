use std::path::{Path, PathBuf};

pub fn run_token_folder(repo_root: &Path) -> PathBuf {
    repo_root.join(receipts::STORE_DIR).join(receipts::TMP_DIR)
}
