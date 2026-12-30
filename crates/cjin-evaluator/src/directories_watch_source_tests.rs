use super::DirectoriesWatchSource;
use cjin_rows::{WatchEventSource, WatchMode};
use std::path::PathBuf;

#[test]
fn only_directories_can_start_the_directories_source() {
    let source = DirectoriesWatchSource::new(&Default::default());
    let folder = PathBuf::from("/repo");
    for mode in [WatchMode::Off, WatchMode::Legacy, WatchMode::Files] {
        let error = source.start(mode, std::slice::from_ref(&folder)).unwrap_err();
        assert_eq!(error.folder, folder);
        assert!(error.cause.contains(&format!("{mode:?}")));
    }
}

#[test]
fn a_start_with_no_root_is_refused() {
    let source = DirectoriesWatchSource::new(&Default::default());
    let error = source.start(WatchMode::Directories, &[]).unwrap_err();
    assert_eq!(error.folder, PathBuf::from("."));
    assert_eq!(error.cause, "no watch root supplied");
}
