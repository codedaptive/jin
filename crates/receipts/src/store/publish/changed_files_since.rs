use std::collections::BTreeMap;
use std::path::Path;

use crate::cover::{code_hash_of_digests, file_digests, CoverRules};
use crate::entries::commit_entries;
use crate::lookup::{changed_since_digests, ChangedFiles};
use crate::receipt::{receipt_files, CodePart, Receipt};

use super::Store;

impl Store {
    pub fn changed_files_since(
        &self,
        receipt: &Receipt,
        under: Option<&[String]>,
        digests: &BTreeMap<String, String>,
        rules: &CoverRules,
    ) -> ChangedFiles {
        let record = Some(receipt.code.files.clone())
            .filter(|files| !files.is_empty())
            .or_else(|| {
                let stored = self.receipt(&receipt.id)?;
                receipt_files(&self.receipt_folder(&stored), &receipt.id).ok().filter(|files| !files.is_empty())
            })
            .or_else(|| self.kept_digests(&receipt.id))
            .or_else(|| commit_digests(&self.root, receipt, under, rules));
        let Some(files) = record else {
            return ChangedFiles::NotKnown;
        };
        let then = Receipt { code: CodePart { files, ..Default::default() }, ..Default::default() };
        ChangedFiles::Named(changed_since_digests(&then, digests, rules))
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
