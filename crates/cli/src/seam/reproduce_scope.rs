//! reproduce_scope: where a reproduce run's receipt is kept, and why when ccjin cannot tell (spec s14).
//! No sibling unit test: it runs git through folder_key. The ZITs
//! integration::left_out_check_file_tests::reproduce_with_failed_listing_says_why (the note) and
//! integration::reproduce_verb_tests::reproduce_verb_refuses_problems_added_during_run (the Problems path) cover it.
use std::path::Path;

use receipts::{ReceiptKey, RunScope};

use super::folder_key::folder_key;
use super::SeamError;

/// The scope of a reproduce receipt keyed `key` for the check `check_id`, and the note its reply carries. A whole run
/// (`RunScope::Whole`, so also in validation/jin/) when the key is the key of the folder's declared check of that id
/// over the folder's code now (`folder_key`); else `RunScope::Reproduce`, kept in the store only. `Err` only for
/// `SeamError::Problems`, the folder's check files having problems (spec s9: exit 2 first), which can show here only
/// when they changed since `refuse_check_file_problems` asked before the run. Any other error of
/// `folder_key` keeps the receipt in the store only with a note: the reply then says why it stays in the store.
pub(super) fn reproduce_scope(
    folder: &Path,
    check_id: &str,
    key: &ReceiptKey,
) -> Result<(RunScope, Option<String>), SeamError> {
    match folder_key(folder, check_id) {
        Ok(Some(own)) if own == *key => Ok((RunScope::Whole, None)),
        Ok(_) => Ok((RunScope::Reproduce, None)),
        Err(e) => Ok((
            RunScope::Reproduce,
            Some(format!(
                "kept in the store only: ccjin cannot tell whether the code it ran is the folder's own code now: {}",
                reason(e)?
            )),
        )),
    }
}

/// Why `folder_key` could not tell the folder's key, as one short clause; `SeamError::Problems` is no reason to keep
/// the receipt in the store and passes on as the error.
fn reason(e: SeamError) -> Result<String, SeamError> {
    let problems = |p: &[crate::report::Problem]| {
        p.iter().map(|p| format!("{}: {}", p.file, p.what)).collect::<Vec<_>>().join("; ")
    };
    Ok(match e {
        SeamError::Problems(_) => return Err(e),
        SeamError::NotGitRepo => "the folder is not in a git repository".to_string(),
        SeamError::NotColocatedJj => "the folder is in a jj workspace that is not colocated with git".to_string(),
        SeamError::CommitUnresolved(c) => format!("commit {c} does not resolve"),
        SeamError::NoCheckFile { .. } => "no jin.toml here".to_string(),
        SeamError::NoCheckFileAt(c) | SeamError::NoCheckFileAtReceipt(c) => format!("commit {c} has no jin.toml"),
        SeamError::Unreadable(p) => format!("files cannot be read: {}", problems(&p)),
        // Unreachable here: folder_key never answers NotReceipts; the arm stays because the match is exhaustive.
        SeamError::NotReceipts(p) => format!(
            "files under validation/jin/ are not receipts: {}",
            p.iter().map(|p| p.file.as_str()).collect::<Vec<_>>().join(", ")
        ),
        SeamError::NotAvailable { tool } => format!("{tool} is not installed"),
        SeamError::CannotReproduce { what, .. } => what,
        SeamError::NoProposal(what) => format!("no jin.toml proposed: {what}"),
        SeamError::LeftOut { paths, .. } => format!(
            "this folder left out paths its checks take in: {}",
            paths.iter().map(|(path, _)| path.as_str()).collect::<Vec<_>>().join(", ")
        ),
        SeamError::Broke(text) => text,
    })
}
