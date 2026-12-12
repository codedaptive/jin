use std::collections::BTreeMap;

use crate::cover::CoverRules;
use crate::lookup::{changed_since_digests, ChangedFiles};
use crate::receipt::{CodePart, Receipt};

use super::Store;

impl Store {
    pub fn changed_files_since(
        &self,
        receipt: &Receipt,
        under: Option<&[String]>,
        digests: &BTreeMap<String, String>,
        rules: &CoverRules,
    ) -> ChangedFiles {
        let Some(files) = self.covered_files(receipt, under, rules) else {
            return ChangedFiles::NotKnown;
        };
        let then = Receipt { code: CodePart { files, ..Default::default() }, ..Default::default() };
        ChangedFiles::Named(changed_since_digests(&then, digests, rules))
    }
}
