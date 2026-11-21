//! The covered code of a check's folder (spec s8): every entry git sees, read from disk, and the hash over the ones
//! the check covers.

mod covered_code;
mod covered_hash;
#[cfg(unix)]
mod git_stdout;
mod in_cover;
#[cfg(unix)]
mod list_folder;
mod parse_listing;
#[cfg(unix)]
mod read_covered_code;
#[cfg(unix)]
mod read_entry;
#[cfg(unix)]
mod submodule_content;

#[cfg(test)]
mod cover_check;
#[cfg(test)]
mod covered_hash_tests;
#[cfg(test)]
mod in_cover_tests;
#[cfg(test)]
mod parse_listing_tests;

pub use covered_code::CoveredCode;
#[cfg(unix)]
pub use read_covered_code::read_covered_code;
