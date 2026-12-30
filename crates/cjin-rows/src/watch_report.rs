use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchReport {
    Written { received: Instant, path: PathBuf },
    Named { received: Instant, path: PathBuf },
    Folder {
        received: Instant,
        folder: PathBuf,
        names: Result<BTreeSet<String>, String>,
    },
    CannotWatch { received: Instant, folder: PathBuf, cause: String },
    Lost { since: Instant, received: Instant, folder: Option<PathBuf> },
}
