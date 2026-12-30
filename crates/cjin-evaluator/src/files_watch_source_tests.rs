use super::FilesWatchSource;
use cjin_rows::{WatchEventSource, WatchMode};
use std::path::PathBuf;

#[test]
fn only_files_can_start_the_files_source() {
    let source = FilesWatchSource::new(&Default::default());
    let folder = PathBuf::from("/repo");
    for mode in [WatchMode::Off, WatchMode::Legacy, WatchMode::Directories] {
        let error = source.start(mode, std::slice::from_ref(&folder)).unwrap_err();
        assert_eq!(error.folder, folder);
        assert!(error.cause.contains(&format!("{mode:?}")));
    }
}
