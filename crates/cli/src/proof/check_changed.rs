use std::collections::BTreeMap;

use checks::{Check, Cover};
use receipts::{
    check_cover_paths, check_cover_rules, code_hash_of_digests, verdict_label, ChangedFiles, Receipt, ReceiptFileError,
    StoredReceipt,
};

use super::{cover_refs_with, StatusReads};
use crate::report::{CheckReport, Verdict};

pub(crate) fn check_changed(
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
    let recorded = match (reads.receipt)(stood) {
        Ok(recorded) => recorded,
        Err(error) => {
            let why = match error {
                ReceiptFileError::Io { error, .. } => format!("receipt {} cannot be read: {error}", receipt.id),
                other => other.to_string(),
            };
            return CheckReport { verdict: Verdict::Unproven, reason: Some(why), ..named };
        }
    };
    let under = cover_paths(check, package);
    let (changed, changed_not_known) = match (reads.changed)(&recorded, under.as_deref(), &digests, &rules) {
        ChangedFiles::Named(changes) => (changes.into_iter().map(|change| change.path).collect(), false),
        ChangedFiles::NotKnown => (Vec::new(), true),
    };
    let reason = (!changed_not_known && changed.is_empty()).then(|| does_not_answer(receipt));
    CheckReport { changed, changed_not_known, verdict: Verdict::Unproven, reason, ..named }
}

fn cover_paths(check: &Check, package: Option<&[String]>) -> Option<Vec<String>> {
    let pins: Vec<String> = runners::pinning_files_for(check.runner.as_deref()).iter().copied().map(String::from).collect();
    match package {
        Some(paths) => check_cover_paths(&Check { cover: Cover::Paths(paths.to_vec()), ..check.clone() }, &pins),
        None => check_cover_paths(check, &pins),
    }
}

fn does_not_answer(receipt: &Receipt) -> String {
    let verdict = verdict_label(receipt.outcome.verdict);
    format!("receipt {} is {verdict}, which does not answer: ccjin run runs the check again", receipt.id)
}
