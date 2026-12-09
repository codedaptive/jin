//! check_changed: why a check's receipt does not answer, naming what changed since it (spec s8, `ccjin status`).
use std::collections::BTreeMap;

use checks::{Check, Cover};
use receipts::{
    changed_since_digests, check_cover_rules, code_hash_of_digests, verdict_label, CodePart, Receipt, ReceiptFileError,
    StoredReceipt,
};

use super::{cover_refs_with, StatusReads};
use crate::report::{CheckReport, Verdict};

/// The check's receipt (the one it stands on, else its latest) does not answer: its code changed (the changed paths
/// say which), or its verdict never answers. A receipt on the same covered-code `hash` reads no entries and digests
/// none (no file can differ), has no changed paths and the does-not-answer reason. Else ccjin's reading of the cover
/// (`cover_refs_with` over `reads.entries`) is borrowed from those entries and each entry of it digested once through
/// `reads.digest`. A package check is read over `package`, the paths the runners crate resolved its package to when it
/// took `hash`, so the package is not resolved a second time (one it cannot resolve gives no `hash` and never reaches
/// here); any other check is read as its cover is written, and `package` (empty for it) is not used. The changed
/// paths are named only when those digests hash to the runners crate's `hash`, the files the key was taken over, and
/// against the covered files the receipt's own file records (`reads.files`, read only then), never the stored
/// receipt's copy. An error reading the entries answers unproven with no changed paths, the error in the reason. So
/// does the receipt's file: one that cannot be read says so with the read's error; one that is not a receipt gives
/// that error's text, which happens only for a file that changed during the call, as the caller answers a check whose
/// folder under validation/jin/ holds such a file without asking here, and drops such a store copy.
pub(super) fn check_changed(
    base: CheckReport,
    stood: &StoredReceipt,
    check: &Check,
    hash: &str,
    package: &[String],
    reads: &StatusReads<'_>,
) -> CheckReport {
    let receipt = &stood.receipt;
    let named = CheckReport {
        receipt: Some(receipt.id.clone()),
        platform: Some(receipt.platform.clone()),
        receipt_verdict: Some(Verdict::Receipt(receipt.outcome.verdict)),
        ..base
    };
    if receipt.code.before == hash {
        return CheckReport {
            changed: Vec::new(),
            verdict: Verdict::Unproven,
            reason: Some(does_not_answer(receipt)),
            ..named
        };
    }
    let package = matches!(check.cover, Cover::Package(_)).then_some(package);
    let cover = match (reads.entries)().map(|entries| cover_refs_with(check, package, entries)) {
        Ok(cover) => cover,
        Err(why) => {
            let why = format!("ccjin cannot name what changed since receipt {}: {why}", receipt.id);
            return CheckReport { verdict: Verdict::Unproven, reason: Some(why), ..named };
        }
    };
    let digests: BTreeMap<String, String> =
        cover.into_iter().map(|entry| (entry.path.clone(), (reads.digest)(entry))).collect();
    let rules = check_cover_rules(check);
    if code_hash_of_digests(&digests, &rules) != hash {
        let why = format!(
            "ccjin cannot name what changed since receipt {}: its reading of the cover and the runners crate's disagree",
            receipt.id
        );
        return CheckReport { verdict: Verdict::Unproven, reason: Some(why), ..named };
    }
    let files = match (reads.files)(stood) {
        Ok(files) => files,
        Err(error) => {
            let why = match error {
                ReceiptFileError::Io { error, .. } => format!("receipt {} cannot be read: {error}", receipt.id),
                other => other.to_string(),
            };
            return CheckReport { verdict: Verdict::Unproven, reason: Some(why), ..named };
        }
    };
    let recorded = Receipt { code: CodePart { files, ..Default::default() }, ..Default::default() };
    let changed: Vec<String> =
        changed_since_digests(&recorded, &digests, &rules).into_iter().map(|change| change.path).collect();
    let reason = changed.is_empty().then(|| does_not_answer(receipt));
    CheckReport { changed, verdict: Verdict::Unproven, reason, ..named }
}

fn does_not_answer(receipt: &Receipt) -> String {
    let verdict = verdict_label(receipt.outcome.verdict);
    format!("receipt {} is {verdict}, which does not answer: ccjin run runs the check again", receipt.id)
}
