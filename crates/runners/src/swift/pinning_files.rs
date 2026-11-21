/// The files that pin a swift check's toolchain and dependencies, relative to the repository root. They go into
/// every cover, so a new lock or toolchain makes the check run again though its `covers` does not name them:
/// `Package.resolved`, SwiftPM's lock of the dependencies' versions at the package root, and `.swift-version`, the
/// toolchain pin swiftly and swiftenv read.
pub const fn pinning_files() -> &'static [&'static str] {
    &["Package.resolved", ".swift-version"]
}
