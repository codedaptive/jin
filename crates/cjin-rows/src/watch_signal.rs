use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchSignal {
    Written(PathBuf),
    Named(PathBuf),
    Folder {
        folder: PathBuf,
        names: Result<BTreeSet<String>, String>,
    },
    Refused { folder: PathBuf, cause: String },
    Lost { since: Instant, folder: Option<PathBuf> },
}
