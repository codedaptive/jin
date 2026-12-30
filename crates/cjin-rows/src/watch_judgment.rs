use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchJudgment {
    Kept,
    Changed(PathBuf),
    Lost,
}
