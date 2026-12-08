//! folder_key: the key a check's receipt would answer for in the folder now (spec s7, s8).
//! No sibling unit test: it runs git and reads the folder. The ZIT
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims covers it.
use std::path::Path;

use checks::CheckIndex;
use receipts::{check_definition_hash_with_index, make_key, DefinitionHash, ReceiptKey};

use super::declared_checks::declared_checks;

/// The key of the check `check_id` declared in the repository holding `folder`, made as `ccjin run` makes it: the
/// covered-code hash of the folder now (`runners::covered_hash_in` over `runners::read_folder`) and the definition
/// hash over an index of the folder's own check files. `None` when the folder declares no sound check of that id, or
/// its check files, its covered code or the key cannot be read: the folder then has no key a receipt could match.
pub(super) fn folder_key(folder: &Path, check_id: &str) -> Option<ReceiptKey> {
    let declared = declared_checks(folder).ok()?;
    let check = declared.checked.checks.iter().find(|check| check.id == check_id)?;
    let hash = runners::read_folder(&declared.top).and_then(|f| runners::covered_hash_in(&f, check)).ok()?;
    let definition = check_definition_hash_with_index(check, &CheckIndex::new(&declared.files));
    make_key(&hash, DefinitionHash::Hex(&definition)).ok()
}
