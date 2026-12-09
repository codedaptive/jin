//! proven_refusals: what `ccjin proven` answers for the commit's problems and the files its commit read refused.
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

/// The error for `problems` (the commit's, already converted) and `refused`, each named relative to `top`, or None
/// when there are none. A refusal that is not `ReceiptFileError::Io` is a problem after `problems`; an Io one is a
/// file it could not read, with `UNREADABLE_AT_COMMIT` as its fix (`refusal_answer`: exit 5 alone, else listed last
/// with exit 2).
pub(crate) fn proven_refusals(top: &Path, problems: Vec<Problem>, refused: &[ReceiptFileError]) -> Option<SeamError> {
    let (unreadable, others): (Vec<_>, Vec<_>) =
        refused.iter().partition(|e| matches!(e, ReceiptFileError::Io { .. }));
    let named = |error: &ReceiptFileError| problem_from_checks(&problem_from_refused(top, error));
    let problems = problems.into_iter().chain(others.into_iter().map(named)).collect();
    let unreadable = unreadable
        .into_iter()
        .map(|error| Problem { fix: UNREADABLE_AT_COMMIT.into(), ..named(error) })
        .collect();
    refusal_answer(problems, unreadable)
}
