use checks::Check;

use crate::cover::{check_cover_rules, code_hash, CoverEntry};

use super::{check_definition_hash, make_key, DefinitionHash, KeyError, ReceiptKey};

/// The key a check's receipt answers for over the given entries: the hash of the entries the check covers, under
/// its `ignore` and `also` rules, and the hash of its definition. The check's own results file is left out even
/// when `also` names it: the run writes it, so it is output, not code (as `runners`' cover does).
pub fn check_key(entries: &[CoverEntry], check: &Check) -> Result<ReceiptKey, KeyError> {
    let code: Vec<CoverEntry> =
        entries.iter().filter(|entry| check.results.as_deref() != Some(entry.path.as_str())).cloned().collect();
    make_key(&code_hash(&code, &check_cover_rules(check)), DefinitionHash::Hex(&check_definition_hash(check)))
}
