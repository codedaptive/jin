//! check_status: what `ccjin status` says of one check from the receipts it is given (spec s8); it runs no check.
use checks::{Check, CheckIndex};
use receipts::{
    check_definition_hash_with_index, check_rules_of, flaky_counts, make_key, standing_for_key, unmatched_for_key,
    verdict_answers, verdict_label, whole_check_receipt, DefinitionHash, Here, Narrowing, ReceiptKey, StoredReceipt,
    Verdict as ReceiptVerdict,
};

use super::answered_by::answered_by;
use super::check_changed::check_changed;
use super::{disputed_report, failed_beside_dispute, latest_receipt, standing_report, StatusReads};
use crate::report::{mismatch_text, CheckReport, OtherReceipt, Verdict};

/// `base` answered for `check` on the code it covers now, by its covered-code `hash` with the package paths that hash
/// was taken over (empty for a check that covers no package), or why that code could not be read, under the caller's
/// `narrowing` (by default this machine's platform and tools; receipts' lookup also requires a valid build signature).
/// The key's definition hash is made with `index`, the caller's one index of the check files, so a measure's numbers
/// are in it; the report says whether `flaky` counts (`flaky_counts`). Where the check stands on its key
/// (`standing_for_key`, under its own rules and `narrowing`) decides it when it can, the whole check's receipt across
/// its named platforms (`whole_check_receipt`: a named platform's `failed`, else `flaky` where flaky does not count,
/// else this machine's) as its answer. Receipts that disagree on the key, with no counted failure beside them, answer
/// disputed (`disputed_report`), with the tests `reads.disputed_tests` names (none when the dispute was not counted); else only a receipt in the shared
/// directory that answers proves or fails it (`standing_report`), and a fresh check's receipt counts only under
/// `--max-age`. A failure beside a dispute on another platform still reports the dispute (`failed_beside_dispute`).
/// Every other case is unproven, with the receipt it nearly had and why it does not answer: the receipt the check
/// stands on, else its latest receipt of this definition, else the newest at all, else none made here, naming what
/// differs where one of the key was made elsewhere; what changed since a named receipt is read over the package paths
/// given (`check_changed`). No answer carries the "made here" note: counting only this machine's receipts is the status
/// default. Once the key is made, every report lists each other named platform's newest receipt beside the answer
/// (`others`, from `standing.others`).
pub fn check_status(
    check: &Check,
    index: &CheckIndex<'_>,
    base: CheckReport,
    hash: Result<(&str, &[String]), &str>,
    candidates: &[StoredReceipt],
    narrowing: &Narrowing,
    reads: &StatusReads<'_>,
) -> CheckReport {
    let rules = check_rules_of(check);
    let base = CheckReport { flaky_counts: flaky_counts(&rules, narrowing), ..base };
    let (hash, package) = match hash {
        Ok(hash) => hash,
        Err(why) => return unproven(base, Some(why.to_string())),
    };
    let definition = check_definition_hash_with_index(check, index);
    let key = match make_key(hash, DefinitionHash::Hex(&definition)) {
        Ok(key) => key,
        Err(error) => return unproven(base, Some(format!("ccjin cannot make this check's key: {error}"))),
    };
    let standing = standing_for_key(candidates, &key, &rules, narrowing);
    let others = standing.others.iter().map(|other| OtherReceipt {
        platform: other.receipt.platform.clone(),
        verdict: other.receipt.outcome.verdict,
        receipt: other.receipt.id.clone(),
    });
    let base = CheckReport { others: others.collect(), ..base };
    let whole = whole_check_receipt(&standing, &rules, narrowing)
        .filter(|whole| verdict_answers(whole.receipt.outcome.verdict))
        .cloned();
    if let (Some(dispute), false) =
        (&standing.dispute, whole.as_ref().is_some_and(|w| w.receipt.outcome.verdict == ReceiptVerdict::Failed))
    {
        return disputed_report(base, dispute, (reads.disputed_tests)(dispute));
    }
    let standing = answered_by(standing, whole, narrowing.now_ms);
    // `here` is left out so the report shows no "made here" note and falls back to what changed below.
    if let Some(report) = standing_report(base.clone(), &standing, &Narrowing { here: None, ..narrowing.clone() }) {
        return match &standing.dispute {
            Some(dispute) => failed_beside_dispute(report, dispute, (reads.disputed_tests)(dispute)),
            None => report,
        };
    }
    // The standing receipt is always one of `candidates` (`standing_for_key` draws from them), so the find matches it;
    // its StoredReceipt is taken from there because its files are read from its folder. With none standing, the
    // latest receipt of this definition is named.
    let named = standing
        .receipt
        .as_ref()
        .and_then(|stood| {
            candidates.iter().find(|c| c.receipt.id == stood.receipt.id && c.in_directory == stood.in_directory)
        })
        .or_else(|| latest_receipt(candidates, &definition));
    match named {
        Some(stored) => check_changed(base, stored, check, hash, package, reads),
        None => definition_changed(base, candidates, &key, narrowing.here.as_ref(), || (reads.anywhere)(check)),
    }
}

fn unproven(base: CheckReport, reason: Option<String>) -> CheckReport {
    CheckReport { verdict: Verdict::Unproven, reason, ..base }
}

/// No receipt of this definition: the newest receipt at all names the definition that changed. With none, under `here`
/// the newest of `key` from any platform and tools (`anywhere`, by `unmatched_for_key`) is named with its verdict and
/// what differs, else the reason says none was made here, naming this platform; without `here` none is named.
fn definition_changed(
    base: CheckReport,
    candidates: &[StoredReceipt],
    key: &ReceiptKey,
    here: Option<&Here>,
    anywhere: impl FnOnce() -> Vec<StoredReceipt>,
) -> CheckReport {
    let newest = candidates.iter().max_by(|a, b| {
        (a.receipt.time.started_ms, &a.receipt.id).cmp(&(b.receipt.time.started_ms, &b.receipt.id))
    });
    if let Some(stored) = newest {
        let why = format!("the check's definition changed since receipt {}", stored.receipt.id);
        return CheckReport { receipt: Some(stored.receipt.id.clone()), ..unproven(base, Some(why)) };
    }
    let Some(here) = here else { return unproven(base, None) };
    let Some((answer, mismatch)) = unmatched_for_key(&anywhere(), key, here) else {
        let why = format!("no receipt for this code made here ({}, with this machine's tool versions)", here.platform);
        return unproven(base, Some(why));
    };
    let (id, verdict) = (answer.receipt.id, verdict_label(answer.receipt.outcome.verdict));
    let why = format!("no receipt for this code made here: receipt {id} ({verdict}) {}", mismatch_text(&mismatch));
    CheckReport { receipt: Some(id), ..unproven(base, Some(why)) }
}
