//! wired_show: what `tn show` answers through the receipts crate.
use super::declared_checks::declared_checks;
use super::seam_error_from_git::seam_error_from_git;
use super::{SeamError, Shown};
use crate::args::ShowArgs;
use std::path::Path;

/// The receipt whose id is `args.receipt` in the repository holding `folder`: first from validation/tensile/
/// (shared), else from the store `.tensile/` among the receipts of the declared checks; `None` when neither holds
/// it. A check file that cannot be read or has problems is not an error here: the directory still answers, and the
/// store's own receipts are not searched, so only validation/tensile/ can find the receipt. The log
/// is read only when asked, through the store, which checks the id's form before it builds any path. It starts
/// nothing.
pub(crate) fn wired_show(folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
    let top = procio::toplevel(folder).map_err(|e| seam_error_from_git(&e))?;
    let store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .tensile/ cannot be opened: {e}")))?;
    let shared = receipts::read_directory(&top).receipts.into_iter().find(|r| r.id == args.receipt);
    let found = match shared {
        Some(receipt) => Some((receipt, true)),
        None => declared_checks(folder).ok().and_then(|d| {
            d.checked.checks.iter().flat_map(|c| store.receipts(&c.id)).find(|s| s.receipt.id == args.receipt)
        }).map(|s| (s.receipt, s.in_directory)),
    };
    let Some((receipt, shared)) = found else {
        return Ok(None);
    };
    let log = if args.log {
        store
            .log(&receipt.id)
            .map_err(|e| SeamError::Broke(format!("the log of receipt {} cannot be read: {e}", receipt.id)))?
    } else {
        None
    };
    Ok(Some(Shown { receipt, shared, log }))
}
