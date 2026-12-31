use std::path::Path;

pub(super) fn fault_key(workspace: &Path) -> String {
    workspace.to_string_lossy().into_owned()
}
