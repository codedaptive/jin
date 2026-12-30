use crate::queued_receipt::QueuedReceipt;
use crate::save_receipt::save_receipt;
use crate::World;
use cjin_discovery::MissingStore;
use cjin_report::Report;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn flush_receipts(
    world: &World, missing: &MissingStore, entries: Vec<QueuedReceipt>, withdrawn: &BTreeMap<usize, String>,
    blocked_nodes: &BTreeSet<String>, report: &mut Report,
) -> Result<(), RunFault> {
    let mut blocked = BTreeSet::new();
    let results: BTreeSet<_> = withdrawn.values().map(String::as_str).collect();
    for entry in entries {
        let receipt = &entry.receipt;
        if depends_on_withdrawal(&entry, blocked_nodes, withdrawn, &results, &blocked) {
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
                crate::refused_receipt::refused_receipt(report, &receipt.node, &receipt.level, &reason);
                blocked.insert(receipt.id());
            }
        }
        report.receipt_to_write = prior;
    }
    Ok(())
}

fn depends_on_withdrawal(
    entry: &QueuedReceipt, nodes: &BTreeSet<String>, withdrawn: &BTreeMap<usize, String>,
    results: &BTreeSet<&str>, blocked: &BTreeSet<String>,
) -> bool {
    let receipt = &entry.receipt;
    nodes.contains(&receipt.node) || withdrawn.range(entry.runs.clone()).next().is_some()
        || receipt.tests.iter().any(|held| results.contains(held.result.as_str()))
        || receipt.children.iter().any(|child| blocked.contains(child))
}

#[cfg(test)]
#[path = "flush_receipts_tests.rs"]
mod tests;
