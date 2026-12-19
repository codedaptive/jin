use super::MissingStore;
use cjin_store::Store;
use std::time::Duration;

impl<'a> MissingStore<'a> {
    pub fn on_clock(inner: &'a (dyn Store + Sync), clock: &'a (dyn Fn() -> Duration + Sync)) -> Self {
        let mut store = Self::new(inner);
        store.clock = Some(clock);
        store
    }
}
