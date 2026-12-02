use std::path::Path;

/// True for a plain file named `*.json` whose name does not start with `.`: the files a receipts folder or the
/// marks folder is read for. Test lists, dotfiles, signatures and other names are not.
pub(crate) fn is_json_file(path: &Path) -> bool {
    let named_json = path.extension().is_some_and(|extension| extension == "json")
        && path.file_name().and_then(|name| name.to_str()).is_some_and(|name| !name.starts_with('.'));
    named_json && path.symlink_metadata().is_ok_and(|meta| meta.is_file())
}
