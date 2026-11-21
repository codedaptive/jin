use super::pinning_files_for::pinning_files_for;

#[test]
fn each_runner_name_gives_its_pinning_files() {
    let cargo: &[&str] = &["Cargo.lock", "rust-toolchain.toml", "rust-toolchain"];
    let none: &[&str] = &[];
    let rows = [
        (Some("cargo"), cargo),
        (Some("junit"), none),
        (Some("tap"), none),
        (None, none),
    ];
    for (runner, expected) in rows {
        assert_eq!(pinning_files_for(runner), expected, "runner: {runner:?}");
    }
}
