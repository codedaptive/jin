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

#[cfg(unix)]
#[test]
fn scripted_cargo_offline_on_a_cold_cache_is_broken() {
    use receipts::Verdict;

    for (label, output, verdict) in [
        (
            "not offline",
            "error: failed to get `itoa` as a dependency of package `probe v0.1.0 (/tmp/probe)`",
            Verdict::Failed,
        ),
        (
            "offline",
            "error: failed to get `itoa` as a dependency of package `probe v0.1.0 (/tmp/probe)`\n\nCaused by:\n  attempting to make an HTTP request, but --offline was specified",
            Verdict::Broken,
        ),
    ] {
        let dir = TempDir::new();
        let cargo_home = dir.outside("cargo-home");
        script(&dir.path("check.sh"), &format!("cat <<'CARGO_LOG'\n{output}\nCARGO_LOG\nexit 101\n"), "");
        let mut check = check(Kind::Test, Some("cargo"), &["sh", "check.sh"]);
        check.env.insert("CARGO_HOME".into(), cargo_home.to_str().unwrap().into());

        let outcome = dir.run(&check).outcome;
        assert_eq!(outcome.verdict, verdict, "{label}");
        if label == "offline" {
            assert_eq!(
                outcome.reason,
                format!(
                    "error: failed to get `itoa` as a dependency of package `probe v0.1.0 (/tmp/probe)`; fill the cargo cache: CARGO_HOME={} cargo fetch",
                    cargo_home.display()
                ),
                "{label}"
            );
            assert_eq!(outcome.exit_code, Some(101), "{label}");
        }
    }
}
