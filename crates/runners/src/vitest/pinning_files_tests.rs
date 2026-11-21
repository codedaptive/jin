use crate::run::pinning_files_for;

#[test]
fn the_registry_gives_vitest_every_lock_file_and_both_node_pins() {
    assert_eq!(
        pinning_files_for(Some("vitest")),
        &[
            "package-lock.json",
            "npm-shrinkwrap.json",
            "pnpm-lock.yaml",
            "yarn.lock",
            "bun.lock",
            "bun.lockb",
            ".nvmrc",
            ".node-version",
        ]
    );
}
