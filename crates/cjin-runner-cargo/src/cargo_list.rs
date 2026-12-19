use super::listing_names::listing_names;
use super::run_command::run_command;
use std::path::Path;

pub(super) fn cargo_list(binary: &Path, cwd: &Path) -> Result<Result<Vec<(String, bool)>, String>, String> {
    let program = binary.to_string_lossy();
    let all = run_command(&program, &["--list", "--format", "terse"], cwd, "listing-timeout")?;
    let excluded = run_command(&program, &["--list", "--ignored", "--format", "terse"], cwd, "listing-timeout")?;
    Ok(listing_names(&program, &all, &excluded))
}
