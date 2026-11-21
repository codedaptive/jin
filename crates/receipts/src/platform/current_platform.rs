use super::platform_name::platform_name;

/// This machine's platform as `<os>-<arch>`, e.g. `macos-arm64` or `linux-x86_64` (spec s4).
pub fn current_platform() -> String {
    platform_name(std::env::consts::OS, std::env::consts::ARCH)
}
