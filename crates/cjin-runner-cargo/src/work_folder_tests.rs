use super::work_folder::work_folder;
use std::path::Path;

#[test]
fn work_folder_is_stable_per_checkout_and_workspace() {
    let state = Path::new("state");
    let first = Path::new("checkout-a");
    let base = work_folder(state, first, first);
    for (top, workspace, same) in [
        ("checkout-a", "checkout-a", true),
        ("checkout-b", "checkout-b", false),
        ("checkout-a", "checkout-a/tools", false),
    ] {
        let dir = work_folder(state, Path::new(top), Path::new(workspace));
        assert_eq!(dir.parent(), Some(Path::new("state/cargo-work")), "{workspace}");
        assert_eq!(dir == base, same, "{workspace}");
    }
}
