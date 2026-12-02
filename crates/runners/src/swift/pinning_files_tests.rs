use crate::run::pinning_files_for;

#[test]
fn a_swift_check_is_pinned_by_the_package_lock_and_the_toolchain_pin() {
    assert_eq!(pinning_files_for(Some("swift")), &["Package.resolved", ".swift-version"]);
}
