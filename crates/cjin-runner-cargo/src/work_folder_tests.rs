use super::work_folder::work_folder;
use std::path::Path;

#[test]
fn work_folder_is_shared_per_state_and_relative_workspace() {
    for (state, top, workspace, expected) in [
        ("state", "checkout-a", "checkout-a", "state/cargo-work/e69de29bb2d1d643"),
        ("state", "checkout-b", "checkout-b", "state/cargo-work/e69de29bb2d1d643"),
        ("state", "checkout-a", "checkout-a/apps/service", "state/cargo-work/a85e753cd142e429"),
        ("state", "checkout-b", "checkout-b/apps/service", "state/cargo-work/a85e753cd142e429"),
        ("other", "checkout-b", "checkout-b", "other/cargo-work/e69de29bb2d1d643"),
    ] {
        let dir = work_folder(Path::new(state), Path::new(top), Path::new(workspace));
        assert_eq!(dir, Path::new(expected), "{state} {workspace}");
    }
}
