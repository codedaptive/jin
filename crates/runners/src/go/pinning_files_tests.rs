#[test]
fn pinning_files_are_gos_module_and_workspace_files_read_through_the_registry() {
    assert_eq!(crate::pinning_files_for(Some("go")), &["go.mod", "go.sum", "go.work", "go.work.sum"]);
}
