use super::platform_name::platform_name;

#[test]
fn aarch64_is_written_arm64() {
    assert_eq!(platform_name("macos", "aarch64"), "macos-arm64");
    assert_eq!(platform_name("linux", "aarch64"), "linux-arm64");
}

#[test]
fn other_architectures_are_kept() {
    assert_eq!(platform_name("linux", "x86_64"), "linux-x86_64");
    assert_eq!(platform_name("windows", "x86"), "windows-x86");
}
