use crate::WatchMode;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResolvedWatch {
    pub mode: WatchMode,
    pub settle_ms: u64,
}
