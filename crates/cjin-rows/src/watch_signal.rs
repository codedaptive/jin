use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchSignal {
    Written(PathBuf),
    Named(PathBuf),
    Folder(PathBuf),
    Lost { since: Instant },
}
