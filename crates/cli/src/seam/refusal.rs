//! refusal: why a repeated receipt cannot be reproduced where `ccjin reproduce` ran it (spec s14).
//! No sibling unit test: `receipts::reproducible_at_commit` and `receipts::ran_on_commit_code` decide; the ZITs
//! integration::reproduce_verb_tests and integration::reproduce_at_verb_tests cover it through `wired_reproduce`.
use receipts::{ran_on_commit_code, reproducible_at_commit, CodePart};

/// What the reason of a receipt that cannot be reproduced from its commit says (spec s14).
const NOT_CLEAN: &str = "the receipt's folder was not clean and its commit's covered code is not what ran";
/// What the reason of a receipt that cannot be reproduced at the `--at` commit says.
const NOT_AT: &str = "the covered code at the --at commit is not what the receipt ran";

/// Why a receipt that ran `code` cannot be reproduced where the covered code hashes to `commit_code`, or `None` when
/// it can. At an `--at` commit (`at`) the hashes alone decide: a clean receipt's folder stood at its own commit.
pub(super) fn refusal(code: &CodePart, at: bool, commit_code: &str) -> Option<&'static str> {
    if at {
        return (!ran_on_commit_code(code, commit_code)).then_some(NOT_AT);
    }
    (!reproducible_at_commit(code, commit_code)).then_some(NOT_CLEAN)
}
