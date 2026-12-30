use crate::{watch_scope::WatchScope, ResolvedWatch, WatchCall, WatchConfig, WatchMode};

impl WatchConfig {
    pub fn resolve(&self, call: WatchCall) -> ResolvedWatch {
        match (self, call) {
            (Self::Boolean(true), WatchCall::Prove | WatchCall::Run) => ResolvedWatch {
                mode: WatchMode::Legacy,
                settle_ms: 0,
            },
            (Self::Table(table), WatchCall::Prove) => ResolvedWatch {
                mode: table.prove.mode.unwrap_or(table.mode).into(),
                settle_ms: table.prove.settle_ms.unwrap_or(table.settle_ms),
            },
            (Self::Table(table), WatchCall::Run) if table.scope == WatchScope::All => {
                ResolvedWatch {
                    mode: table.mode.into(),
                    settle_ms: table.settle_ms,
                }
            }
            _ => ResolvedWatch::default(),
        }
    }
}
