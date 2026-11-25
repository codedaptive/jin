use super::check_folder_names;
use super::directory_root::DIRECTORY;

/// The repo-relative paths of `check_id`'s folders under `validation/tensile/`, in the order receipts reads them
/// (`read_test_list` among others): the folder named by `check_folder_name`, then the raw-id folder when
/// `legacy_check_folder` gives one (the id is one plain name that differs). Each is joined with `/` on every
/// platform, Windows included, as git wants a path at a revision, so each can be passed to git as it is. A `\` in
/// the raw id is a character of its name off Windows, where only `/` separates; on Windows such an id gives only the
/// hashed folder.
pub fn check_folder_candidates(check_id: &str) -> Vec<String> {
    check_folder_names(check_id).into_iter().map(|name| format!("{DIRECTORY}/{name}")).collect()
}
