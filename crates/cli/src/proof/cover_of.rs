//! cover_of: the entries a check covers out of every entry git sees in its folder.
use checks::Check;
use receipts::{check_cover_paths, CoverEntry};

/// The entries of `entries` (every entry git sees, as `runners::cover::read_covered_code` reads them) that `check`
/// covers, in the given order, before receipts applies the ignore and also rules. The covered-code hash comes from
/// the runners crate; this subset only names which files changed since a receipt, so it must be the set that hash
/// was taken over, which `check_status` checks before it names any. The paths are receipts' `check_cover_paths`:
/// none (the whole repository, or a package, which is not resolved to its paths) covers every entry, submodules
/// included. The check's results file is never covered: the run writes it, so it is output, not code.
pub fn cover_of(check: &Check, entries: &[CoverEntry]) -> Vec<CoverEntry> {
    let pinning: Vec<String> = match check.runner.as_deref() {
        Some("cargo") => runners::cargo::pinning_files().iter().map(|path| path.to_string()).collect(),
        _ => Vec::new(),
    };
    let paths = check_cover_paths(check, &pinning);
    entries
        .iter()
        .filter(|entry| check.results.as_deref() != Some(entry.path.as_str()))
        .filter(|entry| paths.as_ref().is_none_or(|paths| paths.iter().any(|base| at_or_under(&entry.path, base))))
        .cloned()
        .collect()
}

/// `/`-bounded: `src` covers `src` and `src/a`, not `srcx`. `""` and `"."` are the top of the repository, as the
/// runners crate reads them, which holds every path (a `"."` in `also` reaches here).
fn at_or_under(path: &str, base: &str) -> bool {
    let base = base.trim_end_matches('/');
    base.is_empty()
        || base == "."
        || path.strip_prefix(base).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
