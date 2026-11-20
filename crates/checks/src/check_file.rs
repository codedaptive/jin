//! One check file as the caller gives it: checks reads no files itself.

/// One `tensile.toml`, given by the caller (who asks git which files exist).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckFile {
    /// Repository-relative path with `/` separators: `tensile.toml`, `crates/x/tensile.toml`.
    pub path: String,
    /// The file's whole text.
    pub text: String,
}
