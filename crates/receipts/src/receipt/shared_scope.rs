use super::{Receipt, RunScope};

/// The scope of a receipt read from the shared directory or a commit, where no scope file travels: `Reach` when it
/// carries a reach member or its selection is `reach`, else `Whole`.
pub(crate) fn shared_scope(receipt: &Receipt) -> RunScope {
    if receipt.reach.is_some() || receipt.selection == "reach" {
        RunScope::Reach
    } else {
        RunScope::Whole
    }
}
