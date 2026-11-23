//! The words the check file proposal uses when a file it reads cannot be read: what reads it, and the fix.
//! Two consts in one file: they are the proposal's error wording, always passed together to `read_toml_file` by its
//! callers for the proposal (`cargo_packages`, `read_cargo_package`, `has_pytest`); one file keeps the two in step.

/// What reads the files a proposal is made from, as `read_toml_file` names it in an error.
pub(crate) const PROPOSAL_READER: &str = "the check file proposal";

/// What the user does when a file the proposal reads is wrong.
pub(crate) const PROPOSAL_FIX: &str = "fix it, or write tensile.toml by hand";
