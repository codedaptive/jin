use crate::proof::{not_receipt_fix, repo_relative};
use std::path::Path;

pub(super) fn signature_problems(top: &Path, heads: &[receipts::ReceiptHead]) -> Vec<checks::Problem> {
    heads
        .iter()
        .filter(|head| !receipts::signature_valid(&head.without_files))
        .map(|head| {
            let receipt = &head.without_files;
            let file = repo_relative(top, &head.folder.join(format!("{}.json", receipt.id)));
            let what = match (&receipt.build, &receipt.signature) {
                (Some(build), Some(_)) => {
                    format!("its signature does not match its build {build}, so it proves nothing")
                }
                (Some(_), None) => "has no signature, so it proves nothing".to_string(),
                (None, _) => "has no build, so its signature proves nothing".to_string(),
            };
            checks::Problem { fix: not_receipt_fix(std::slice::from_ref(&file)), file, line: 1, col: 1, what }
        })
        .collect()
}
