use crate::{NotReady, NotYetWhy, StopKind};
use std::fmt;
use std::path::PathBuf;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TingError {
    NotFound,
    NoIndex(PathBuf),
    NothingIndexedUnder(String),
    TooOld(String),
    NotYet { folder: PathBuf, why: NotYetWhy },
    NotReady(NotReady),
    Stopped(StopKind, String),
    Other(String),
}

impl fmt::Display for TingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("Ting not found. Put ccting on PATH or set CJIN_CCTING to its path."),
            Self::NoIndex(top) => write!(f, "Ting has no index of {0}. Run ccting init {0}.", top.display()),
            Self::NothingIndexedUnder(folder) => write!(f, "Ting has nothing indexed under {folder}."),
            Self::TooOld(v) => write!(f, "Ting {v} cannot list test files and levels; ccting tests needs Ting 1.0.1 or later. Install Ting 1.0.1 or later, or set CJIN_CCTING to its path."),
            Self::NotYet { folder, why } => match why {
                NotYetWhy::Building => write!(f, "Ting is still building its index of {}: cannot run yet. Run the same command again once Ting is done.", folder.display()),
                NotYetWhy::Queued(n) => write!(f, "Ting has the index of {} queued at place {n}: cannot run yet. Run the same command again once Ting is done.", folder.display()),
                NotYetWhy::Silent(seconds) => write!(f, "Ting did not answer within {seconds} s about {}: cannot run yet. Run the same command again once Ting answers.", folder.display()),
            },
            Self::NotReady(r) => write!(f, "Ting is not ready: {r}"),
            Self::Stopped(_, text) => write!(f, "Ting was stopped: {text}"),
            Self::Other(message) => write!(f, "Ting failed: {message}"),
        }
    }
}

impl std::error::Error for TingError {}
