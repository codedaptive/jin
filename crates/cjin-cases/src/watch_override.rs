use crate::table_watch_mode::TableWatchMode;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct WatchOverride {
    pub(crate) mode: Option<TableWatchMode>,
    pub(crate) settle_ms: Option<u64>,
}
