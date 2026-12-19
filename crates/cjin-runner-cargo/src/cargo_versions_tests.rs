mod cargo_versions {
    use crate::cargo_versions::cargo_versions;

    #[test]
    fn parses_both_versions_or_neither() {
        let rustc = Some("rustc 1.83.0 (90b35a623 2024-11-26)\nbinary: rustc\nhost: aarch64-apple-darwin\nrelease: 1.83.0\n");
        let cargo = Some("cargo 1.83.0 (5ffbef321 2024-10-29)\n");
        let both = Some(vec![
            ("rustc".into(), "1.83.0 (90b35a623 2024-11-26)".into()),
            ("cargo".into(), "1.83.0 (5ffbef321 2024-10-29)".into()),
        ]);
        for (name, compiler, tool, expected) in [
            ("full", rustc, cargo, both.clone()),
            ("warning", rustc, Some("warning: config\ncargo  1.83.0 (5ffbef321 2024-10-29)  \n"), both),
            ("missing rustc", None, cargo, None),
            ("missing cargo", rustc, None, None),
            ("no rustc line", Some("binary: rustc\nrelease: 1.83.0\n"), cargo, None),
            ("empty cargo", rustc, Some("cargo \n"), None),
        ] {
            assert_eq!(cargo_versions(compiler, tool), expected, "{name}");
        }
    }
}
