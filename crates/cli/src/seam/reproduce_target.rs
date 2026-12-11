//! reproduce_target: what `ccjin reproduce` runs again, from its arguments and the store (spec s14).
//! No sibling unit test: it reads a real store. The ZITs
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims and
//! integration::reproduce_at_verb_tests::reproduce_verb_at_reproduces_where_the_commit_holds_the_receipts_code
//! cover it.
use receipts::{FullReceipt, Store};

use super::adhoc_words::adhoc_words;
use super::SeamError;
use crate::args::{ClaimArg, ReproduceArgs};
use crate::run_step;

/// The check id, the commit to run it at, the receipt it repeats and the claim it is compared with. A receipt id
/// (`args.receipt`) is looked up in `store` (validation/jin/ or the store alone) and gives its check, the commit
/// (`--at` when given, else the receipt's own) and itself; `--check`, `--at` and `--claim` give the check, the commit
/// and the claim. A receipt the store does not know, or one that names no commit when `--at` is not given, is
/// `CannotReproduce`, and so are arguments of neither form. The fix for a receipt with no commit runs its check again
/// (`run_step`): a declared check by its id quoted as one sh word, an ad hoc one by `--` and its command words
/// (`adhoc_words` of the store's receipt), each one sh word.
pub(super) fn reproduce_target(
    args: &ReproduceArgs,
    store: &Store,
) -> Result<(String, String, Option<FullReceipt>, Option<ClaimArg>), SeamError> {
    match (&args.receipt, &args.check, &args.at, &args.claim) {
        (Some(id), ..) => {
            let first = store
                .full_receipt(id)
                .ok_or_else(|| cannot(format!("no receipt {id} here"), "ccjin show <check> names a check's receipt"))?;
            let check = first.receipt.check.id.clone();
            let Some(commit) = args.at.clone().or_else(|| first.receipt.code.commit.clone()) else {
                let adhoc = store.receipt(id).map(|stored| adhoc_words(&stored)).unwrap_or_default();
                let fix = format!("it cannot be reproduced: run the check again: {}", run_step(&check, &adhoc, &[]));
                return Err(cannot(format!("receipt {id} names no commit"), &fix));
            };
            Ok((check, commit, Some(first), None))
        }
        (None, Some(check), Some(at), Some(claim)) => Ok((check.clone(), at.clone(), None, Some(claim.clone()))),
        _ => Err(cannot(
            "ccjin reproduce needs a receipt id, with --at <commit> if wanted, or --check <id> --at <commit> --claim \
             <name>=<value>"
                .to_string(),
            "ccjin reproduce <receipt> [--at <commit>]",
        )),
    }
}

fn cannot(what: String, fix: &str) -> SeamError {
    SeamError::CannotReproduce { what, fix: fix.to_string() }
}
