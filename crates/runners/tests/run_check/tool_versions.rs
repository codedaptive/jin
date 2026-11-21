use super::support::{check, TempDir};
use checks::Kind;
use std::fs;

#[test]
fn cargo_check_records_the_tool_versions_it_can_read() {
    for (label, missing_rustc, expected_keys) in [
        ("both tools available", false, &["cargo", "rustc"][..]),
        ("rustc cannot start", true, &["cargo"][..]),
    ] {
        let dir = TempDir::new();
        fs::create_dir(dir.path("src")).unwrap();
        fs::write(dir.path(".gitignore"), "Cargo.lock\n").unwrap();
        fs::write(dir.path("Cargo.toml"), "[package]\nname = \"ignored-tests\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
        fs::write(dir.path("src/lib.rs"), "#[test]\n#[ignore]\nfn ignored_one() {}\n#[test]\n#[ignore]\nfn ignored_two() {}\n").unwrap();
        let mut check = check(Kind::Test, Some("cargo"), &["cargo", "test", "--offline"]);
        check.env.insert("CARGO_TARGET_DIR".into(), dir.outside("target").to_str().unwrap().into());
        check.env.insert("CARGO_HOME".into(), dir.outside("cargo-home").to_str().unwrap().into());
        check.env.insert("RUSTC_WRAPPER".into(), String::new());
        if missing_rustc {
            check.env.insert("RUSTC".into(), dir.outside("no-such-rustc").to_str().unwrap().into());
        }

        let versions = runners::tool_versions(&check, &dir.path(""));
        assert_eq!(versions.keys().map(String::as_str).collect::<Vec<_>>(), expected_keys, "{label}: {versions:?}");
        for version in versions.values() {
            assert!(version.as_bytes().first().is_some_and(u8::is_ascii_digit), "{label}: {versions:?}");
        }
    }
}
