//! `CoverError`: why a package cover could not be worked out, and whether the reader failed.

/// The error `resolve_package_cover` and `propose_check_file_with_also` give: a message naming the problem and its
/// fix, and whether it is a read failure.
///
/// A read failure is the reader failing to read a file or list a folder: the run could not finish, and the check
/// file is not at fault. Every other error is unresolved: the repository's content does not give a package cover
/// (no such package, a name in two folders, a manifest that is not a file, not UTF-8 or not valid TOML, a path
/// dependency outside the repository or without a `Cargo.toml`, a run command whose `-p`, `--package` or
/// `--manifest-path` is bad, or a check whose cover or runner is not one a package cover is for), or does not give
/// a proposal (each such error is listed on `propose_check_file_with_also`). It prints as its message.
///
/// An unresolved error may also be marked as finding no package: the run may build every member of a virtual workspace,
/// with no `[package]` at or above the check file, or a `--manifest-path` naming a manifest with `[workspace]` and no
/// `[package]` (`find_package` says which of its errors carry it). Inside the crate, `outside_members` reads that
/// mark; outside it, the error is unresolved like any other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverError {
    /// Crate-visible so its `Display`, in its own file, can print it; outside the crate it is private.
    pub(crate) message: String,
    read_failure: bool,
    no_package: bool,
}

impl CoverError {
    /// An error in the repository's content: the package cover cannot be resolved from it.
    pub(crate) fn unresolved(message: String) -> Self {
        Self { message, read_failure: false, no_package: false }
    }

    /// An unresolved error that finds no package: the run may build every member of a virtual workspace.
    pub(crate) fn no_package(message: String) -> Self {
        Self { message, read_failure: false, no_package: true }
    }

    /// The reader could not read a file or list a folder.
    pub(crate) fn read_failure(message: String) -> Self {
        Self { message, read_failure: true, no_package: false }
    }

    /// Whether the reader could not read a file or list a folder, so the run could not finish.
    pub fn is_read_failure(&self) -> bool {
        self.read_failure
    }

    /// Whether the error finds no package, as `no_package` makes it.
    pub(crate) fn is_no_package(&self) -> bool {
        self.no_package
    }
}

#[cfg(test)]
#[path = "cover_error_tests.rs"]
mod cover_error_tests;
