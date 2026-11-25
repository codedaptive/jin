use std::path::{Path, PathBuf};

use crate::directory::check_folder_name;

use super::layout::RECEIPTS;

/// The store's folder of one check's receipts: `<base>/receipts/<check_folder_name(check_id)>`.
pub(super) fn store_check_dir(base: &Path, check_id: &str) -> PathBuf {
    base.join(RECEIPTS).join(check_folder_name(check_id))
}
