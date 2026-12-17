//! A test binary's test names.
use super::run_command::run_command;
use std::collections::BTreeSet;
use std::path::Path;

/// Lists libtest cases and marks those that only run with an explicit opt-in.
pub(super) fn cargo_list(binary: &Path, cwd: &Path) -> Result<Vec<(String, bool)>, String> {
    let program = binary.to_string_lossy();
    let (all, excluded) = std::thread::scope(|scope| {
        let h = scope.spawn(|| run_command(&program, &["--list", "--ignored", "--format", "terse"], cwd));
        let all = run_command(&program, &["--list", "--format", "terse"], cwd);
        let excluded = h.join().unwrap_or_else(|_| Err("cargo list worker panicked".into()));
        (all, excluded)
    });
    let (all, excluded) = (all?, excluded?);
    let ignored: BTreeSet<_> = names(&excluded).collect();
    Ok(names(&all).map(|name| (name.to_owned(), ignored.contains(name))).collect())
}

fn names(output: &str) -> impl Iterator<Item = &str> {
    output.lines().filter_map(|line| line.strip_suffix(": test"))
}
