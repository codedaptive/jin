use super::ran_on_commit_code;
use crate::receipt::CodePart;

/// Whether a receipt can be reproduced from its commit (spec s14). `commit_code` is the covered-code hash of the
/// receipt's commit, which the caller computes. A clean folder always can; otherwise, including when cleanness
/// is unknown, only when `ran_on_commit_code`: the commit's covered code is what ran and it did not move under
/// the run.
pub fn reproducible_at_commit(code: &CodePart, commit_code: &str) -> bool {
    code.clean == Some(true) || ran_on_commit_code(code, commit_code)
}
