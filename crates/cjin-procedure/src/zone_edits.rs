use cjin_rows::{changed_files, ABSENT};
use cjin_runner::RunFault;
use cjin_store::Store;
use std::collections::BTreeMap;

pub(crate) fn zone_edits(
    store: &dyn Store,
    levels: &[String],
    zone: &str,
    code: &str,
    now: &BTreeMap<String, String>,
) -> Result<Vec<(String, String, String)>, RunFault> {
    for level in levels {
        let Some(receipt) = store.receipt_for(zone, level, code).map_err(|e| format!("4:{e}"))? else {
            continue;
        };
        let then = receipt.files;
        return Ok(changed_files(&then, now).into_iter().map(|file| {
            let before = then.get(&file).cloned().unwrap_or_else(|| ABSENT.into());
            let after = now.get(&file).cloned().unwrap_or_else(|| ABSENT.into());
            (file, before, after)
        }).collect());
    }
    Ok(Vec::new())
}

#[cfg(test)]
#[path = "zone_edits_tests.rs"]
mod zone_edits_tests;
