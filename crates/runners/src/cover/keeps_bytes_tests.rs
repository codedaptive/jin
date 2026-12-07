use super::keeps_bytes::keeps_bytes;

#[test]
fn keeps_bytes_is_true_only_for_a_file_named_cargo_toml() {
    let rows = [
        ("Cargo.toml", true),
        ("crates/a/Cargo.toml", true),
        ("crates/a/Cargo.toml.bak", false),
        ("xCargo.toml", false),
        ("Cargo.lock", false),
        ("src/lib.rs", false),
    ];
    let failures: Vec<&str> =
        rows.iter().filter(|(path, want)| keeps_bytes(path) != *want).map(|(path, _)| *path).collect();
    assert!(failures.is_empty(), "{failures:?}");
}
