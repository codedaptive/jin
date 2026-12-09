use checks::{Check, CheckFile, CheckIndex};

use crate::cover::{entry_digest, CoverEntry};

use super::{check_key_with, KeyError, ReceiptKey};

/// The key a check's receipt answers for over the given entries: the hash of the entries the check covers, under
/// its `ignore` and `also` rules, and the hash of its definition with a measure's numbers, read from `files`, the
/// check files the check was read from. The check's own results file is left out even when `also` names it: the
/// run writes it, so it is output, not code (as `runners`' cover does).
pub fn check_key(entries: &[CoverEntry], check: &Check, files: &[CheckFile]) -> Result<ReceiptKey, KeyError> {
    check_key_with(&entries.iter().collect::<Vec<_>>(), check, &CheckIndex::new(files), &entry_digest)
}
