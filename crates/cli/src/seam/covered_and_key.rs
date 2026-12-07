//! covered_and_key: what one check of `ccjin run` reads before it starts, and its key (spec s8).
use super::keyed_cover::KeyedCover;
use crate::proof::package_paths_at;
use checks::{Check, CheckFile};
use receipts::{check_definition_hash_with, make_key, DefinitionHash};
use runners::CoveredCode;
use std::path::Path;

/// The code `check` covers in the repository at `top` (`before` when already read, its error the check's; with None
/// read here), its definition hash made with `files`, its key, and its package cover's paths (`package_paths_at`),
/// worked out once here from the manifests as that read holds them, before the run can change them; or why the check
/// is broken. A package cover that cannot be resolved breaks the check as a read that fails does.
pub(super) fn covered_and_key(
    check: &Check,
    files: &[CheckFile],
    top: &Path,
    before: Option<Result<CoveredCode, String>>,
) -> Result<KeyedCover, String> {
    let covered = before.unwrap_or_else(|| runners::cover::read_covered_code(check, top))?;
    let package = package_paths_at(&runners::EntriesReader::at(top, &covered.entries), check)?;
    let definition = check_definition_hash_with(check, files);
    let key = make_key(&covered.hash, DefinitionHash::Hex(&definition))
        .map_err(|error| format!("ccjin cannot make this check's key: {error}"))?;
    Ok(KeyedCover { covered, definition, key, package })
}
