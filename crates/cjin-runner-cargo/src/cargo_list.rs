//! A test binary's test names.

use super::Cargo;
use std::path::Path;

/// The names `<binary> --list --format terse` prints for its tests (benches left out).
pub(super) fn cargo_list(runner: &Cargo, binary: &Path, cwd: &Path) -> Result<Vec<String>, String> {
    let out = runner.run_command(&binary.to_string_lossy(), &["--list", "--format", "terse"], cwd)?;
    Ok(out.lines().filter_map(|l| l.strip_suffix(": test")).map(str::to_string).collect())
}
