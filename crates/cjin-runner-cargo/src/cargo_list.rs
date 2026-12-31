use super::listing_names::listing_names;
use cjin_runner::BoundFaults;
use std::path::Path;

pub(super) fn cargo_list(
    binary: &Path, cwd: &Path, faults: &BoundFaults, root: &str,
) -> Result<Result<Vec<(String, bool)>, String>, cjin_runner::StepFault> {
    let all = cjin_runner::run_listing(
        &cjin_runner::cmd(binary, &["--list", "--format", "terse"], cwd, &[]), "listing-timeout", faults, root,
    )?;
    let excluded = cjin_runner::run_listing(
        &cjin_runner::cmd(binary, &["--list", "--ignored", "--format", "terse"], cwd, &[]), "listing-timeout", faults, root,
    )?;
    Ok(listing_names(&binary.to_string_lossy(), &all, &excluded))
}
