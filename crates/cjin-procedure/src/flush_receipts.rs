use crate::queued_receipt::QueuedReceipt;
use crate::save_receipt::save_receipt;
use crate::World;
use cjin_discovery::MissingStore;
use cjin_report::Report;
use cjin_runner::RunFault;
use std::collections::BTreeSet;

pub(crate) fn flush_receipts(
    world: &World, missing: &MissingStore, entries: Vec<QueuedReceipt>, withdrawn: &BTreeSet<usize>, report: &mut Report,
) -> Result<(), RunFault> {
    let mut blocked = BTreeSet::new();
    for entry in entries {
        let receipt = &entry.receipt;
        if withdrawn.range(entry.runs.clone()).next().is_some() || receipt.children.iter().any(|child| blocked.contains(child)) {
            blocked.insert(receipt.id());
            continue;
        }
        let prior = report.receipt_to_write;
        report.receipt_to_write = true;
        if missing.unusable() {
            break;
        }
        match save_receipt(world, missing, &entry, report)? {
            Ok(id) if id.is_empty() => break,
            Ok(_) => {}
            Err(reason) => {
                let line = format!("{} {}: the store refused its receipt: {reason}", receipt.node, receipt.level);
                report.keep_first_unkept_line(&line);
                report.add_finding(line);
                blocked.insert(receipt.id());
            }
        }
        report.receipt_to_write = prior;
    }
    Ok(())
}
