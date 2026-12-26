use crate::store_call::StoreCall;
use cjin_procedure::{prune_request, PruneContext};
use cjin_report::Report;
use cjin_runner::RunFault;
use cjin_store::History;

pub(crate) fn prune_saved<H: History + ?Sized>(
    prune: &PruneContext<'_>, db: &H, call: &StoreCall, report: &mut Report,
) -> Result<(), RunFault> {
    if call.unusable() {
        return Ok(());
    }
    let prune = prune_request(prune)?;
    if prune.live.is_none() {
        return Ok(());
    }
    if let Err(reason) = db.prune(&prune) {
        cjin_cases::push_prune_not_done(&mut report.findings, &reason);
    }
    Ok(())
}
