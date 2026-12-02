use super::{Receipt, RunScope};

/// The scope of a receipt read from the shared directory or a commit, where no scope file travels: `Only` when it
/// carries `only` names or its selection is `only`, since a partial run never answers (spec s7 store table, s13);
/// else `Reach` when it carries a reach member or its selection is `reach`; else `Whole`.
pub(crate) fn shared_scope(receipt: &Receipt) -> RunScope {
    if receipt.only.is_some() || receipt.selection == "only" {
        RunScope::Only
    } else if receipt.reach.is_some() || receipt.selection == "reach" {
        RunScope::Reach
    } else {
        RunScope::Whole
    }
}
