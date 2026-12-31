use super::metadata_args;

#[test]
fn metadata_locks_only_tracked_workspaces() {
    assert_eq!(metadata_args("a/Cargo.toml", "host", false),
        ["metadata", "--format-version", "1", "--filter-platform", "host", "--manifest-path", "a/Cargo.toml"]);
    assert_eq!(metadata_args("a/Cargo.toml", "host", true),
        ["metadata", "--format-version", "1", "--filter-platform", "host", "--manifest-path", "a/Cargo.toml", "--locked"]);
}
