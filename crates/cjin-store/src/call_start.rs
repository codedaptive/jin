use crate::CallKind;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallStart {
    pub pid: u32,
    pub started_ms: i64,
    pub folder: PathBuf,
    pub commit: Option<String>,
    pub kind: CallKind,
}
