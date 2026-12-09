//! proven_refusals: what `ccjin proven` answers for the commit's problems and the files its commit read could not read.
use super::problem_from_checks::problem_from_checks;
use super::refusal_answer::refusal_answer;
use super::SeamError;
use crate::proof::problem_from_refused;
use crate::report::Problem;
use receipts::ReceiptFileError;
use std::path::Path;

/// The fix for a receipt at the commit that git cannot read: the blob is git's, so no permission change brings it
/// back, and git fsck only finds the damaged objects; they are restored from elsewhere.
const UNREADABLE_AT_COMMIT: &str = "git cannot read this receipt at the commit: find the damaged objects with git fsck \
                                    and restore them, then run ccjin proven again";

/// The error for `problems` (the commit's, already converted) and the `ReceiptFileError::Io` ones of `refused`, each
/// named relative to `top`, or None when there are none. An Io refusal is a file it could not read, with
/// `UNREADABLE_AT_COMMIT` as its fix (`refusal_answer`: exit 5 alone, else listed after `problems` with exit 2). A
/// refusal that is not Io (a file that is not a receipt) is no error here: `wired_proven` answers the check whose
/// folder holds it.
pub(crate) fn proven_refusals(top: &Path, problems: Vec<Problem>, refused: &[ReceiptFileError]) -> Option<SeamError> {
    let unreadable = refused
        .iter()
        .filter(|e| matches!(e, ReceiptFileError::Io { .. }))
        .map(|error| problem_from_checks(&problem_from_refused(top, error)))
        .map(|problem| Problem { fix: UNREADABLE_AT_COMMIT.into(), ..problem })
        .collect();
    refusal_answer(problems, unreadable)
}
