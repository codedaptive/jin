use crate::{failed_key::failed_key, refuse_failed::refuse_failed, untracked::untracked, untracked_line::untracked_line, Refused};
use cjin_rows::Row;
use cjin_store::Store;
use std::collections::BTreeSet;

pub(crate) fn failed_listing(
    refused: &mut Refused,
    current: &dyn Fn(&Row) -> String,
    db: &dyn Store,
    source: &str,
    (message, reads): (String, Vec<Row>),
    tracked: &dyn Fn(&str) -> bool,
    keep_failed: bool,
) -> Result<(), String> {
    refuse_failed(refused, current, db, source, message.clone(), false)?;
    let files: BTreeSet<_> = untracked(&reads, tracked).collect();
    if !files.is_empty() {
        refused.untracked.push(untracked_line(source, files));
    } else if keep_failed && !reads.is_empty() {
        db.save_inventory(source, &failed_key(&reads, &message), &reads, &[], &[])?;
    }
    Ok(())
}
