use std::path::{Component, Path, PathBuf};

/// The folder named by the raw `check_id`, beside `folder`, the check's folder named by `check_folder_name`
/// (`check_dir`, or the store's own folder for the check under `.tensile/receipts/`): receipts and lists kept under
/// the raw id are read from it. `None` when the id is not one plain name (a separator, a drive prefix, `.` or `..`
/// would point somewhere else) or is already `folder`'s name.
pub fn legacy_check_folder(folder: &Path, check_id: &str) -> Option<PathBuf> {
    let mut components = Path::new(check_id).components();
    let plain = matches!(components.next(), Some(Component::Normal(name)) if name == check_id)
        && components.next().is_none();
    if !plain || folder.file_name().is_some_and(|name| name == check_id) {
        return None;
    }
    Some(folder.parent()?.join(check_id))
}
