//! The platform records are kept for.

/// `<os>-<arch>`, as Rust names them (`macos-aarch64`).
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
