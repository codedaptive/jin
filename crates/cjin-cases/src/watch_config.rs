use crate::WatchTable;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchConfig {
    Boolean(bool),
    Table(WatchTable),
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self::Boolean(false)
    }
}
