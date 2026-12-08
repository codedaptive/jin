//! cover_refs_with: the entries a check covers out of every entry git sees, borrowed, a package cover's paths given.
use checks::{in_cover, Check};
use receipts::CoverEntry;

/// The entries of `entries` (every entry git sees: one folder read's, or a commit's) that `check` covers, borrowed
/// from `entries` in the given order, before receipts applies the ignore and also rules: those `checks::in_cover`
/// covers with the pinning files of the check's runner (`runners::pinning_files_for`), so never what
/// `checks::is_never_covered` names nor the check's own results file (spec s4). `package` is a package cover's paths,
/// already worked out (`covered_hash_and_package_in` or `package_paths_at`); None stands for no paths, so a package
/// cover given None covers only its `also`, the file it starts and the pinning files. `package` is not read for a
/// repository or paths cover. A package at the top of the repository (`""` or `"."`) is all of it.
pub fn cover_refs_with<'e>(
    check: &Check,
    package: Option<&[String]>,
    entries: &'e [CoverEntry],
) -> Vec<&'e CoverEntry> {
    let pins = runners::pinning_files_for(check.runner.as_deref());
    let package = package.unwrap_or_default();
    entries.iter().filter(|entry| in_cover(&entry.path, check, package, pins)).collect()
}
