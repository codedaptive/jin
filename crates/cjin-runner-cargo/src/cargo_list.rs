use super::listing_names::listing_names;
use super::run_command::run_command;
use std::path::Path;

pub(super) fn cargo_list(binary: &Path, cwd: &Path) -> Result<Result<Vec<(String, bool)>, String>, String> {
    let all = run_command(binary.as_os_str(), &["--list", "--format", "terse"], cwd, "listing-timeout")?;
    let excluded = run_command(binary.as_os_str(), &["--list", "--ignored", "--format", "terse"], cwd, "listing-timeout")?;
    Ok(listing_names(&binary.to_string_lossy(), &all, &excluded))
}
