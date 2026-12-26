use super::ting_fault::TingFault;
use cjin_ting::{Reach, Ting};
use std::collections::BTreeSet;

pub(crate) fn init_known(ting: &dyn Ting, fault: &TingFault, until: std::time::Instant) -> Result<BTreeSet<String>, cjin_runner::RunFault> {
    let refusal = |e| crate::ting_refusal::ting_refusal(fault.top, fault.command, e);
    ting.check_fresh(until, fault.left_out).map_err(refusal)?;
    let listing = ting.test_listing(fault.left_out).map_err(refusal)?;
    fault.usable(Reach { stale: listing.stale, ..Reach::default() })?;
    Ok(listing.files.into_iter().map(|file| file.path).collect())
}
