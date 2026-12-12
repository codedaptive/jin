use std::collections::BTreeMap;
use std::path::Path;

use crate::cover::{code_hash_of_digests, file_digests, CoverRules};
use crate::entries::commit_entries;
use crate::receipt::{receipt_files, Receipt};

use super::Store;

impl Store {
    pub fn covered_files(
        &self,
        receipt: &Receipt,
        under: Option<&[String]>,
        rules: &CoverRules,
    ) -> Option<BTreeMap<String, String>> {
        self.kept_digests(&receipt.id)
            .filter(|files| !files.is_empty())
            .or_else(|| (!receipt.code.files.is_empty()).then(|| receipt.code.files.clone()))
            .or_else(|| {
                let stored = self.receipt(&receipt.id)?;
                receipt_files(&self.receipt_folder(&stored), &receipt.id).ok().filter(|files| !files.is_empty())
            })
            .or_else(|| commit_digests(&self.root, receipt, under, rules).filter(|files| !files.is_empty()))
    }
}

fn commit_digests(
    root: &Path,
    receipt: &Receipt,
    under: Option<&[String]>,
    rules: &CoverRules,
) -> Option<BTreeMap<String, String>> {
    let commit = receipt.code.commit.as_deref().filter(|_| receipt.code.clean == Some(true))?;
    let entries = commit_entries(root, commit, under).ok()?;
    Some(file_digests(&entries, rules)).filter(|tree| code_hash_of_digests(tree, rules) == receipt.code.before)
}
