// codechi:test zut
#[test]
fn parses_both_versions_or_neither() {
    let rustc = "rustc 1.83.0 (90b35a623 2024-11-26)\nbinary: rustc\nhost: aarch64-apple-darwin\nrelease: 1.83.0\n";
    let cargo = "cargo 1.83.0 (5ffbef321 2024-10-29)\n";
    let both = Some(vec![
        ("rustc".into(), "1.83.0 (90b35a623 2024-11-26)".into()),
        ("cargo".into(), "1.83.0 (5ffbef321 2024-10-29)".into()),
    ]);
    for (name, compiler, tool, expected) in [
        ("full", rustc, cargo, both.clone()),
        ("warning", rustc, "warning: config\ncargo  1.83.0 (5ffbef321 2024-10-29)  \n", both),
        ("no rustc line", "binary: rustc\nrelease: 1.83.0\n", cargo, None),
        ("empty cargo", rustc, "cargo \n", None),
    ] {
        assert_eq!(super::cargo_versions(compiler, tool), expected, "{name}");
    }
}
