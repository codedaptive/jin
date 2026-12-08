use super::support::{check, script, TempDir};
use checks::Kind;
use std::fs;

#[test]
fn scripted_cargo_check_records_the_shimmed_cargo_version() {
    let dir = TempDir::new();
    fs::create_dir(dir.outside("bin")).unwrap();
    script(
        &dir.outside("bin").join("cargo"),
        "echo 'cargo 1.75.0 (shim 2024-01-01)'\n",
        "echo cargo 1.75.0 (shim 2024-01-01)\r\n",
    );
    let rustc = script(
        &dir.outside("rustc"),
        "echo 'rustc 1.76.0 (shim 2024-01-01)'\n",
        "echo rustc 1.76.0 (shim 2024-01-01)\r\n",
    );
    let run: &[&str] = if cfg!(windows) { &["cmd", "/C", "check.cmd"] } else { &["sh", "check.sh"] };
    let mut check = check(Kind::Test, Some("cargo"), run);
    check.env.insert("RUSTC".into(), rustc.to_str().unwrap().into());
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(std::iter::once(dir.outside("bin")).chain(std::env::split_paths(&inherited))).unwrap();
    check.env.insert("PATH".into(), path.to_str().unwrap().into());

    let versions = runners::tool_versions(&check, &dir.path(""));
    assert_eq!(versions.get("cargo").map(String::as_str), Some("1.75.0"));
    assert_eq!(versions.get("rustc").map(String::as_str), Some("1.76.0"));
}
