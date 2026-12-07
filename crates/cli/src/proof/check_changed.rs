//! check_changed: why a check's latest receipt does not answer, naming what changed since it (spec s8, `ccjin status`).
use std::collections::BTreeMap;

use checks::Check;
use receipts::{changed_since_digests, check_cover_rules, code_hash_of_digests, verdict_label, Receipt};

use super::{cover_refs_at, StatusReads};
use crate::report::{CheckReport, Verdict};

/// The check's latest receipt does not answer: its code changed (the changed paths say which), or its verdict never
/// answers. A receipt on the same covered-code `hash` reads no entries and digests none (no file can differ), has no
/// changed paths and the does-not-answer reason. Else ccjin's reading of the cover (`cover_refs_at` over
/// `reads.entries`, manifests read under `reads.top`) is borrowed from those entries and each entry of it digested
/// once through `reads.digest`; the changed paths are named only when those digests hash to the runners crate's
/// `hash`, the files the key was taken over. An error reading the entries or the cover (a package it cannot resolve)
/// is in the reason.
pub(super) fn check_changed(
    base: CheckReport,
    receipt: &Receipt,
    check: &Check,
    hash: &str,
    reads: &StatusReads<'_>,
) -> CheckReport {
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
    let cover = match (reads.entries)()
        .and_then(|entries| cover_refs_at(&runners::EntriesReader::at(reads.top, entries), check, entries))
    {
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
    let changed: Vec<String> =
        changed_since_digests(receipt, &digests, &rules).into_iter().map(|change| change.path).collect();
    let reason = changed.is_empty().then(|| does_not_answer(receipt));
    CheckReport { changed, verdict: Verdict::Unproven, reason, ..named }
}

fn does_not_answer(receipt: &Receipt) -> String {
    let verdict = verdict_label(receipt.outcome.verdict);
    format!("receipt {} is {verdict}, which does not answer: ccjin run runs the check again", receipt.id)
}
