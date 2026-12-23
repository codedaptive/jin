use crate::store_call::StoreCall;
use cjin_procedure::{prune_request, PruneContext};
use cjin_store::History;

pub(crate) fn prune_saved<H: History + ?Sized>(prune: &PruneContext<'_>, db: &H, call: &StoreCall) {
    if call.unusable() {
        return;
    }
    let Ok(prune) = prune_request(prune) else { return };
    if prune.live.is_some() {
        let _ = db.prune(&prune);
    }
}
