//! A test binary's test names.

use crate::run::run_command;
use std::path::Path;

/// The names `<binary> --list --format terse` prints for its tests (benches left out).
pub fn cargo_list(binary: &Path, cwd: &Path) -> Result<Vec<String>, String> {
    let out = run_command(&binary.to_string_lossy(), &["--list", "--format", "terse"], cwd)?;
    Ok(out.lines().filter_map(|l| l.strip_suffix(": test")).map(str::to_string).collect())
}
