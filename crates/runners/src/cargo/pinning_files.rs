/// The files that pin a cargo check's toolchain and dependencies, relative to the repository root. They go into
/// every cover, so a new lock file or toolchain makes the check run again though its `covers` does not name them.
pub const fn pinning_files() -> &'static [&'static str] {
    &["Cargo.lock", "rust-toolchain.toml", "rust-toolchain"]
}
