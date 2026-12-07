use super::{code_hash_of_digests, file_digests_with, CoverEntry, CoverRules};

/// The covered-code hash with each covered entry's digest taken from `digest` (`entry_digest`, or a cache of it by
/// path), for the crate's callers that keep such a cache: `code_hash_of_digests` over those digests.
pub(crate) fn code_hash_with<'a>(
    entries: &[&'a CoverEntry],
    rules: &CoverRules,
    digest: &dyn Fn(&'a CoverEntry) -> String,
) -> String {
    code_hash_of_digests(&file_digests_with(entries, rules, digest), rules)
}
