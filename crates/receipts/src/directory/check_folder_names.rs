use std::iter;
use std::path::Path;

use super::{check_folder_name, legacy_check_folder};

/// The names of `check_id`'s folder in the order its files are read: `check_folder_name(check_id)`, then the raw id
/// when `legacy_check_folder` gives a folder for it beside the hashed one (the id is one plain name that differs).
pub(crate) fn check_folder_names(check_id: &str) -> Vec<String> {
    let hashed = check_folder_name(check_id);
    let legacy = legacy_check_folder(Path::new(&hashed), check_id).is_some();
    iter::once(hashed).chain(legacy.then(|| check_id.to_owned())).collect()
}
