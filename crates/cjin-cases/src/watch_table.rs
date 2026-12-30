use crate::{
    table_watch_mode::TableWatchMode, watch_override::WatchOverride, watch_scope::WatchScope,
};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WatchTable {
    pub(crate) mode: TableWatchMode,
    pub(crate) scope: WatchScope,
    pub(crate) settle_ms: u64,
    pub(crate) prove: WatchOverride,
}

impl Default for WatchTable {
    fn default() -> Self {
        Self {
            mode: TableWatchMode::default(),
            scope: WatchScope::default(),
            settle_ms: 1000,
            prove: WatchOverride::default(),
        }
    }
}
