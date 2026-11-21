//! wired_show: what `tn show` answers through the receipts crate.
use super::seam_error_from_git::seam_error_from_git;
use super::{SeamError, Shown};
use crate::args::ShowArgs;
use std::path::Path;

/// The receipt whose id is `args.receipt` in the repository holding `folder`, found by id in validation/tensile/
/// (shared) or the store `.tensile/`: any check's receipt, declared or not, with or without a check file. `None`
/// when neither holds it or the id is malformed. The answer comes from the index `open_store` has just loaded, so
/// no refresh is needed. The log is read only when asked, through the store, which checks the id's form before it
/// builds any path. It starts nothing.
pub(crate) fn wired_show(folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
    let top = procio::toplevel(folder).map_err(|e| seam_error_from_git(&e))?;
    let store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .tensile/ cannot be opened: {e}")))?;
    let Some(stored) = store.receipt(&args.receipt) else {
        return Ok(None);
    };
    let log = if args.log {
        store
            .log(&stored.receipt.id)
            .map_err(|e| SeamError::Broke(format!("the log of receipt {} cannot be read: {e}", stored.receipt.id)))?
    } else {
        None
    };
    Ok(Some(Shown { receipt: stored.receipt, shared: stored.in_directory, log }))
}
