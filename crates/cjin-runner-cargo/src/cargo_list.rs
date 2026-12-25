use super::listing_names::listing_names;
use std::path::Path;

pub(super) fn cargo_list(binary: &Path, cwd: &Path) -> Result<Result<Vec<(String, bool)>, String>, String> {
    let all = cjin_runner::run_listing(
        &cjin_runner::cmd(binary, &["--list", "--format", "terse"], cwd, &[]), "listing-timeout",
    )?;
    let excluded = cjin_runner::run_listing(
        &cjin_runner::cmd(binary, &["--list", "--ignored", "--format", "terse"], cwd, &[]), "listing-timeout",
    )?;
    Ok(listing_names(&binary.to_string_lossy(), &all, &excluded))
}
