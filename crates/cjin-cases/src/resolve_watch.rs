use crate::{ResolvedWatch, WatchCall, WatchConfig, WatchMode};

impl WatchConfig {
    pub fn resolve(&self, call: WatchCall) -> ResolvedWatch {
        let (mode, settle_ms) = match (self, call) {
            (Self::Boolean(true), WatchCall::Prove) => (WatchMode::Legacy, 0),
            (Self::Table(table), WatchCall::Prove) => (
                table.prove.mode.unwrap_or(table.mode).into(),
                table.prove.settle_ms.unwrap_or(table.settle_ms),
            ),
            _ => return ResolvedWatch::default(),
        };
        match mode {
            WatchMode::Off => ResolvedWatch::default(),
            _ => ResolvedWatch { mode, settle_ms },
        }
    }
}

#[cfg(test)]
#[path = "resolve_watch_tests.rs"]
mod resolve_watch_tests;
