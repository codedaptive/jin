//! folder_key: the key a check's receipt would answer for in the folder now (spec s7, s8).
//! No sibling unit test: it runs git and reads the folder. The ZIT
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims covers it.
use std::path::Path;

use checks::CheckIndex;
use receipts::{check_definition_hash_with_index, make_key, DefinitionHash, ReceiptKey};

use super::declared_checks::declared_checks;
use super::problem_from_checks::problem_from_checks;
use super::SeamError;

/// The key of the check `check_id` declared in the repository holding `folder`, made as `ccjin run` makes it: the
/// covered-code hash of the folder now (`runners::covered_hash_in` over `runners::read_folder`) and the definition
/// hash over an index of the folder's own check files. `Ok(None)` when the folder has no check file or declares no
/// check of that id: no receipt can match it. `Err(SeamError::Problems)` when the folder's check files have problems
/// (spec s9: exit 2 first), whether or not `declared_checks` refused them itself; its other refusals pass on as they
/// are; `Err(SeamError::Broke)` with a short reason when the covered code or the key cannot be read or made.
pub(super) fn folder_key(folder: &Path, check_id: &str) -> Result<Option<ReceiptKey>, SeamError> {
    let declared = match declared_checks(folder) {
        Err(SeamError::NoCheckFile) => return Ok(None),
        other => other?,
    };
    if !declared.checked.problems.is_empty() {
        return Err(SeamError::Problems(declared.checked.problems.iter().map(problem_from_checks).collect()));
    }
    let Some(check) = declared.checked.checks.iter().find(|check| check.id == check_id) else {
        return Ok(None);
    };
    let hash = runners::read_folder(&declared.top)
        .and_then(|f| runners::covered_hash_in(&f, check))
        .map_err(SeamError::Broke)?;
    let definition = check_definition_hash_with_index(check, &CheckIndex::new(&declared.files));
    make_key(&hash, DefinitionHash::Hex(&definition)).map(Some).map_err(|e| SeamError::Broke(e.to_string()))
}
