//! One check file as the caller gives it: checks reads no files itself.

/// One `jin.toml`, given by the caller (who asks git which files exist).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckFile {
    /// Repository-relative path with `/` separators: `jin.toml`, `crates/x/jin.toml`.
    pub path: String,
    /// The file's whole text.
    pub text: String,
}
