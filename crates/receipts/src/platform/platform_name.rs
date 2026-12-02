/// `<os>-<arch>`. Rust's `aarch64` is written `arm64`, the name macOS gives it and the spec's platform names use;
/// other names are kept.
pub(super) fn platform_name(os: &str, arch: &str) -> String {
    let arch = match arch {
        "aarch64" => "arm64",
        other => other,
    };
    format!("{os}-{arch}")
}
