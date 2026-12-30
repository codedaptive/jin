use crate::{WatchReport, WatchedChanges};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum RunWatchReports {
    #[default]
    Off,
    Legacy(WatchedChanges),
    Table(Vec<WatchReport>),
}
