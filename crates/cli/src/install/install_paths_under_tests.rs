use std::path::{Path, PathBuf};

use super::InstallPaths;

#[test]
fn the_paths_under_a_home() {
    assert_eq!(
        InstallPaths::under(Path::new("/home/ann")),
        InstallPaths {
            bin_dir: PathBuf::from("/home/ann/.local/bin"),
            binary: PathBuf::from("/home/ann/.local/bin/ccjin"),
            state_dir: PathBuf::from("/home/ann/.local/state/ccjin"),
            record: PathBuf::from("/home/ann/.local/state/ccjin/installed"),
        }
    );
}
