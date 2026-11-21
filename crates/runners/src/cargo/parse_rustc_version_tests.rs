use super::parse_rustc_version;

#[test]
fn reads_rustc_version_lines() {
    let rows: [(&str, Option<&str>); 9] = [
        ("rustc 1.82.0 (f6e511eec 2024-10-15)\n", Some("1.82.0")),
        ("rustc 1.84.0-nightly (abc123def 2024-10-01)\n", Some("1.84.0-nightly")),
        ("\n   \nrustc 1.80.1 (3f5fd8dd4 2024-08-06)\nbinary: rustc\n", Some("1.80.1")),
        ("", None),
        ("\n  \n", None),
        ("cargo 1.82.0 (8f40fc59f 2024-08-21)\n", None),
        ("rustc\n", None),
        ("rustc version unknown\n", None),
        ("warning: something odd\nrustc 1.82.0 (f6e511eec 2024-10-15)\n", None),
    ];
    for (output, expected) in rows {
        assert_eq!(parse_rustc_version(output).as_deref(), expected, "output: {output:?}");
    }
}
