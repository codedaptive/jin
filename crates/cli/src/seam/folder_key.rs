//! folder_key: the key a check's receipt would answer for in the folder now (spec s7, s8).
//! No sibling unit test: it runs git and reads the folder. The ZIT
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims covers it.
use std::path::Path;

use checks::CheckIndex;
use receipts::{check_definition_hash_with_index, make_key, DefinitionHash, ReceiptKey};

use super::declared_checks::declared_checks;
use super::SeamError;

/// The key of the check `check_id` declared in the repository holding `folder`, made as `ccjin run` makes it: the
/// covered-code hash of the folder now (`runners::covered_hash_in` over `runners::read_folder`) and the definition
/// hash over an index of the folder's own check files. `Ok(None)` when the folder declares no sound check of that id
/// (no check file, or none of that id): no receipt can match it. `Err` with a short reason in plain words when the
/// folder's check files, its covered code or the key cannot be read: whether a receipt matches is then unknown.
pub(super) fn folder_key(folder: &Path, check_id: &str) -> Result<Option<ReceiptKey>, String> {
    let declared = match declared_checks(folder) {
        Err(SeamError::NoCheckFile) => return Ok(None),
        Err(e) => return Err(reason(&e)),
        Ok(declared) => declared,
    };
    let Some(check) = declared.checked.checks.iter().find(|check| check.id == check_id) else {
        return Ok(None);
    };
    let hash = runners::read_folder(&declared.top).and_then(|f| runners::covered_hash_in(&f, check))?;
    let definition = check_definition_hash_with_index(check, &CheckIndex::new(&declared.files));
    make_key(&hash, DefinitionHash::Hex(&definition)).map(Some).map_err(|e| e.to_string())
}

/// Why `declared_checks` could not read the folder's checks, as one short clause.
fn reason(e: &SeamError) -> String {
    let problems = |p: &[crate::report::Problem]| {
        p.iter().map(|p| format!("{}: {}", p.file, p.what)).collect::<Vec<_>>().join("; ")
    };
    match e {
        SeamError::NotGitRepo => "the folder is not in a git repository".to_string(),
        SeamError::NotColocatedJj => "the folder is in a jj workspace that is not colocated with git".to_string(),
        SeamError::CommitUnresolved(c) => format!("commit {c} does not resolve"),
        SeamError::NoCheckFile => "no jin.toml here".to_string(),
        SeamError::NoCheckFileAt(c) => format!("commit {c} has no jin.toml"),
        SeamError::Problems(p) => format!("the check files have problems: {}", problems(p)),
        SeamError::Unreadable(p) => format!("files cannot be read: {}", problems(p)),
        SeamError::NotAvailable { tool } => format!("{tool} is not installed"),
        SeamError::CannotReproduce { what, .. } => what.clone(),
        SeamError::NoProposal(what) => format!("no jin.toml proposed: {what}"),
        SeamError::LeftOut { paths, .. } => format!(
            "this folder left out paths its checks take in: {}",
            paths.iter().map(|(path, _)| path.as_str()).collect::<Vec<_>>().join(", ")
        ),
        SeamError::Broke(text) => text.clone(),
    }
}
