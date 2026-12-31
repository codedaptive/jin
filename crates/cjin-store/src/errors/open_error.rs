use crate::{SetAside, Unread};
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    Missing(PathBuf),
    UpgradeRequired(PathBuf),
    Newer { path: PathBuf, found: i32, ours: i32 },
    Older { path: PathBuf, found: i32, ours: i32 },
    NotLocal { path: PathBuf, file_system: String },
    NotThisRepository { path: PathBuf, recorded: String, asked: String },
    Busy(String),
    Unreadable(String),
    AfterSetAside { set_aside: SetAside, error: Box<OpenError> },
    WithUnread { unread: Vec<Unread>, error: Box<OpenError> },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        super::Unusable::new(match self {
            Self::Missing(path) => return write!(f, "no database at {}", path.display()),
            Self::UpgradeRequired(path) => return write!(f,
                "{0} was written by an earlier Jin, which this Jin cannot open; nothing in it was changed. \
                 Its results are not needed: move it aside and run the same command to start a fresh store", path.display()),
            Self::Older { path, found, ours } => return write!(f,
                "the database {} has schema {found}, older than this program's {ours}; run a command that writes first",
                path.display()),
            Self::NotThisRepository { path, recorded, asked } => return write!(f,
                "the database {} records the repository {recorded}, not {asked}", path.display()),
            Self::Newer { path, found, ours } => format!(
                "the database {} has schema {found}, newer than this program's {ours}; install the newer program",
                path.display(),
            ),
            Self::NotLocal { path, file_system } => format!(
                "{} is on a {file_system} file system; keep the database on a local disk", path.display()),
            Self::Busy(why) => format!("the database stayed busy for 30 seconds ({why})"),
            Self::Unreadable(why) => format!("database error: {why}"),
            Self::AfterSetAside { error, .. } | Self::WithUnread { error, .. } => return error.fmt(f),
        }).fmt(f)
    }
}

impl std::error::Error for OpenError {}

impl From<OpenError> for String {
    fn from(error: OpenError) -> String {
        error.to_string()
    }
}

#[cfg(test)]
#[path = "open_error_tests.rs"]
mod tests;
