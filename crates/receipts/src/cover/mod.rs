//! The covered-code hash: which entries a check covers, each entry's digest and the hash over them all.

mod bytes_digest;
mod check_cover_paths;
mod check_cover_rules;
mod code_hash;
mod code_hash_with;
mod cover_entry;
mod cover_paths;
mod cover_rules;
mod covered_entries;
mod covered_entry_refs;
mod entry_content;
mod entry_digest;
mod file;
mod file_digests;
mod file_digests_with;
mod file_with_id;
mod ignore_matches;

pub use bytes_digest::bytes_digest;
pub use check_cover_paths::check_cover_paths;
pub use check_cover_rules::check_cover_rules;
pub use code_hash::code_hash;
pub(crate) use code_hash_with::code_hash_with;
pub use cover_entry::CoverEntry;
pub(crate) use cover_paths::cover_paths;
pub use cover_rules::CoverRules;
pub use covered_entries::covered_entries;
use covered_entry_refs::covered_entry_refs;
pub use entry_content::EntryContent;
pub use entry_digest::entry_digest;
pub use file_digests::file_digests;
use file_digests_with::file_digests_with;
pub use ignore_matches::ignore_matches;

#[cfg(test)]
mod bytes_digest_tests;
#[cfg(test)]
mod check_cover_paths_tests;
#[cfg(test)]
mod check_cover_rules_tests;
#[cfg(test)]
mod code_hash_tests;
#[cfg(test)]
mod code_hash_with_tests;
#[cfg(test)]
mod cover_entry_tests;
#[cfg(test)]
mod cover_paths_tests;
#[cfg(test)]
mod cover_rules_tests;
#[cfg(test)]
mod covered_entries_tests;
#[cfg(test)]
mod covered_entry_refs_tests;
#[cfg(test)]
mod entry_content_tests;
#[cfg(test)]
mod entry_digest_tests;
#[cfg(test)]
mod file_digests_tests;
#[cfg(test)]
mod file_digests_with_tests;
#[cfg(test)]
mod file_tests;
#[cfg(test)]
mod file_with_id_tests;
#[cfg(test)]
mod ignore_matches_tests;
