//! `keeps_bytes`: the files a folder read holds the bytes of, beside their git id.

/// Whether the file at `path` (repository-relative, with `/`) is named exactly `Cargo.toml`. These are the
/// manifests checks reads through a reader with no repository top (`EntriesReader::new`, which cli's `cover_of` and
/// refusal check use to resolve a package cover), so a folder read keeps their bytes beside their id; they
/// are small.
pub(crate) fn keeps_bytes(path: &str) -> bool {
    path.rsplit('/').next() == Some("Cargo.toml")
}
