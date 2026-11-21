//! The covered-code hash: which entries a check covers, each entry's digest and the hash over them all.

mod code_hash;
mod cover_entry;
mod cover_rules;
mod covered_entries;
mod entry_content;
mod entry_digest;
mod file_digests;
mod ignore_matches;
mod is_tensile_path;

pub use code_hash::code_hash;
pub use cover_entry::CoverEntry;
pub use cover_rules::CoverRules;
pub use covered_entries::covered_entries;
pub use entry_content::EntryContent;
pub use entry_digest::entry_digest;
pub use file_digests::file_digests;
pub use ignore_matches::ignore_matches;
pub use is_tensile_path::is_tensile_path;

#[cfg(test)]
mod code_hash_tests;
#[cfg(test)]
mod covered_entries_tests;
#[cfg(test)]
mod entry_digest_tests;
#[cfg(test)]
mod file_digests_tests;
#[cfg(test)]
mod ignore_matches_tests;
#[cfg(test)]
mod is_tensile_path_tests;
