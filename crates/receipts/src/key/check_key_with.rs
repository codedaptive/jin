use checks::{Check, CheckIndex};

use crate::cover::{check_cover_rules, code_hash_with, CoverEntry};

use super::{check_definition_hash_with_index, make_key, DefinitionHash, KeyError, ReceiptKey};

/// `check_key` over borrowed entries, each covered entry's digest taken from `digest` (`entry_digest`, or a cache of
/// it), so many checks key one commit's read without copying its bytes or hashing a path's entry twice. The check's own
/// results file is left out by reference, even when `also` names it: the run writes it, so it is output, not code.
/// The definition part's measure numbers come from `index`, so many checks share one parse of the check files.
pub(crate) fn check_key_with<'a>(
    entries: &[&'a CoverEntry],
    check: &Check,
    index: &CheckIndex<'_>,
    digest: &dyn Fn(&'a CoverEntry) -> String,
) -> Result<ReceiptKey, KeyError> {
    let code: Vec<&'a CoverEntry> =
        entries.iter().copied().filter(|entry| check.results.as_deref() != Some(entry.path.as_str())).collect();
    let definition = check_definition_hash_with_index(check, index);
    make_key(&code_hash_with(&code, &check_cover_rules(check), digest), DefinitionHash::Hex(&definition))
}
