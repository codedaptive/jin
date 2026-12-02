/// The files that pin a go check's toolchain and dependencies, relative to the repository top: the module and
/// workspace files and their checksums. They go into every cover, so a changed dependency or `go`/`toolchain` line
/// makes the check run again though its `covers` does not name them. A file the repository does not have adds
/// nothing: the cover keeps only the entries the repository's listing holds.
pub(crate) const fn pinning_files() -> &'static [&'static str] {
    &["go.mod", "go.sum", "go.work", "go.work.sum"]
}
