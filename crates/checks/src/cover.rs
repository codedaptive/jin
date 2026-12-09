//! The code a check's receipt stands for (spec s4 `covers`).

/// What a check covers. Whatever the variant, `validation/jin/`, `.jin/` and every `jin.toml` are never part of it
/// (spec s4): whoever hashes a cover leaves out every path `is_never_covered` names, `.` and the default included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cover {
    /// The whole repository: the default when `covers` is absent.
    Repository,
    /// The listed items, paths and globs together, in the order written: each repository-relative and normalised,
    /// globs resolved from the file's folder the same way as paths. `cover_item_covers` says what each item covers;
    /// `CheckIndex::cover_positions` gives each item's line and column.
    Paths(Vec<String>),
    /// `covers = "package"`, with `package` when given. Recorded as written; `package_cover` resolves it against the manifests.
    Package(Option<String>),
}
