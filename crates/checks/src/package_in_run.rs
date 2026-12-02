//! `PackageInRun`: the package a cargo command names, by name, by manifest, or both.

/// What a check's run command says about its package; `package_from_run` gives one only when at least one is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PackageInRun {
    /// The name given with `-p` or `--package`.
    pub(crate) name: Option<String>,
    /// The repository-relative path of the `Cargo.toml` given with `--manifest-path`.
    pub(crate) manifest: Option<String>,
}
