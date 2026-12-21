use crate::store_call::StoreCall;
use cjin_procedure::{prune_request, PruneContext};
use cjin_store::History;

pub(super) fn prune_saved(ctx: &PruneContext<'_>, db: &dyn History, call: &StoreCall) {
    if call.unusable() {
        return;
    }
    let Ok(prune) = prune_request(ctx) else { return };
    if prune.live.is_none() {
        return;
    }
    let _ = db.prune_after_stop(&prune);
}
