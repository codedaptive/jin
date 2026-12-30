use crate::caller_env_now::caller_env_now;
use crate::config_digest_now::config_digest_now;
use crate::queued_receipt::QueuedReceipt;
use crate::World;
use cjin_discovery::MissingStore;
use cjin_report::Report;
use cjin_runner::RunFault;
use cjin_store::REFUSED_RECEIPT;

pub(crate) fn save_receipt(
    world: &World, missing: &MissingStore, entry: &QueuedReceipt, report: &mut Report,
) -> Result<Result<String, String>, RunFault> {
    let receipt = &entry.receipt;
    let rid = match world.store.save_receipt_with_config(receipt, &caller_env_now(world), &config_digest_now(world)) {
        Ok(saved) => saved,
        Err(why) if why.starts_with(REFUSED_RECEIPT) => return Ok(Err(why[REFUSED_RECEIPT.len()..].to_owned())),
        Err(why) => return Err(RunFault::Failed(crate::store_write_fault::store_write_fault(&why))),
    };
    if !entry.kept.is_empty() {
        crate::hold_answered::hold_answered(world, missing, &[], &entry.kept)?;
    }
    if rid.is_empty() {
        return Ok(Ok(rid));
    }
    let saved = world.store.receipt(&rid).map_err(|e| format!("4:{e}"))?;
    let (id, level) = (&receipt.node, &receipt.level);
    report.saved_runs = entry.runs.end;
    if entry.left_out > 0 {
        report.findings.push(format!(
            "{id} {level}: {} listed tests in {} files were left out: they declare no level and have no level to run at, \
             so its receipt stands only for the tests it holds (partial).", entry.left_out, entry.left_files,
        ));
    }
    crate::held_carried::held_carried(report, id, level, &rid, entry.previous.as_ref(), saved.as_ref());
    Ok(Ok(rid))
}
