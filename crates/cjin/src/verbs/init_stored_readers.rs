use super::init_readers::init_readers;
use crate::context::Context;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn init_stored_readers(
    open: &dyn Fn() -> Result<Context, String>,
    paths: &BTreeSet<String>,
) -> BTreeMap<String, BTreeSet<String>> {
    if paths.is_empty() {
        return BTreeMap::new();
    }
    open().and_then(|ctx| with_store(&ctx, OpenMode::ReadOnly, &StoreCall::new(), &mut |db| init_readers(db, paths)))
        .unwrap_or_default()
}
