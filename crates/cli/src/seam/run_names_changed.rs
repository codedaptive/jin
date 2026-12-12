use super::receipt_from_file::receipt_from_file;
use crate::proof::{check_changed, StatusReads};
use crate::report::{CheckReport, OtherReceipt};
use checks::Check;
use receipts::{Receipt, Store, StoredReceipt};
use runners::CoveredCode;

pub(super) fn run_names_changed(
    store: &Store,
    all: &[StoredReceipt],
    latest: Option<&Receipt>,
    check: &Check,
    covered: &CoveredCode,
    package: Option<&[String]>,
) -> (Vec<String>, bool, Option<OtherReceipt>) {
    let Some(stood) = latest.and_then(|receipt| {
        all.iter().filter(|s| s.receipt.id == receipt.id).max_by_key(|s| s.in_directory)
    }) else {
        return Default::default();
    };
    if stood.receipt.code.before == covered.hash {
        return Default::default();
    }
    let reads = StatusReads {
        entries: &|| Ok(&covered.entries),
        digest: &receipts::entry_digest,
        receipt: &|stored| receipt_from_file(store, stored, &receipts::read_full_receipt_file),
        changed: &|r, under, digests, rules| store.changed_files_since(r, under, digests, rules),
        disputed_tests: &|_| Vec::new(),
        anywhere: &|_| Vec::new(),
    };
    let report = check_changed(CheckReport::default(), stood, check, &covered.hash, package.unwrap_or_default(), &reads);
    let since = OtherReceipt {
        platform: stood.receipt.platform.clone(),
        verdict: stood.receipt.outcome.verdict,
        receipt: stood.receipt.id.clone(),
    };
    let unknown = report.changed.is_empty();
    (report.changed, unknown, Some(since))
}
