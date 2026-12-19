use super::{BTreeSet, Cargo, Execution, Mutex};

impl<'a> Cargo<'a> {
    pub fn new(ctx: Execution<'a>, visible: &'a BTreeSet<String>) -> Self {
        Self { ctx, visible, base: None, started: Mutex::new(false), parallel: Default::default(), access: Default::default(), reads: None, store: Default::default(), outputs: Mutex::default(), builds: Mutex::default(), rebuilt: Mutex::default(), metadata: Mutex::default(), listing_only: false, ting: None, ting_failed: Default::default(), placed: Mutex::default(), modules: Mutex::default(), slot: Mutex::default(), notes: Mutex::default(), protected: Mutex::default(), compiled: Mutex::default(), places_loaded: Mutex::default() }
    }
}
