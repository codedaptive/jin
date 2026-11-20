use super::pinning_files;

#[test]
fn names_the_lock_file_and_both_toolchain_files() {
    assert_eq!(pinning_files(), &["Cargo.lock", "rust-toolchain.toml", "rust-toolchain"]);
}
