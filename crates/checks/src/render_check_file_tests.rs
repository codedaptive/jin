use crate::cargo_package::CargoPackage;
use crate::render_check_file::render_check_file;

const HEADER: &str = r#"# Checks proposed from this repository's shape (SPEC-tensile-2026-11-20 s4). Edit them as the repository needs.
# Each cargo check selects its package by its manifest path: covers = "package" stands for that package, the
# packages it depends on by path, and the files at the top of the repository other than its .md files (s8).
"#;

fn package(name: &str, lib: bool, bins: bool, integration: bool) -> CargoPackage {
    CargoPackage { name: name.into(), folder: format!("crates/{name}"), lib, bins, integration }
}

#[test]
fn render_check_file_writes_each_packages_checks_then_pytest() {
    let core_lib_and_tests = r#"
[[check]]
id     = "core-unit"
run    = "cargo test --manifest-path crates/core/Cargo.toml --lib"
covers = "package"
level  = "unit"

[[check]]
id     = "core-integration"
run    = "cargo test --manifest-path crates/core/Cargo.toml --test '*'"
covers = "package"
level  = "integration"
"#;
    let app_bins_only = r#"
[[check]]
id     = "app-unit"
run    = "cargo test --manifest-path crates/app/Cargo.toml --bins"
covers = "package"
level  = "unit"
"#;
    let both_targets = r#"
[[check]]
id     = "ccjin-unit"
run    = "cargo test --manifest-path crates/ccjin/Cargo.toml --lib --bins"
covers = "package"
level  = "unit"
"#;
    let top_package = r#"
[[check]]
id     = "solo-unit"
run    = "cargo test --manifest-path Cargo.toml --lib"
covers = "package"
level  = "unit"
"#;
    // The path `my crates/a"b/Cargo.toml` double-quoted for split_command, then escaped again for the TOML string.
    let quoted_folder = r#"
[[check]]
id     = "odd-unit"
run    = "cargo test --manifest-path \"my crates/a\\\"b/Cargo.toml\" --lib"
covers = "package"
level  = "unit"
"#;
    let pytest = r#"
# pytest at the top of the repository, covering the whole repository.
[[check]]
id  = "pytest"
run = "pytest"
"#;
    let solo = CargoPackage { name: "solo".into(), folder: ".".into(), lib: true, bins: false, integration: false };
    let odd = CargoPackage { name: "odd".into(), folder: "my crates/a\"b".into(), lib: true, bins: false, integration: false };
    let rows: [(&str, Vec<CargoPackage>, bool, String); 7] = [
        ("lib and integration", vec![package("core", true, false, true)], false, format!("{HEADER}{core_lib_and_tests}")),
        ("bins only, no integration", vec![package("app", false, true, false)], false, format!("{HEADER}{app_bins_only}")),
        ("a package with nothing gives no table", vec![package("empty", false, false, false)], false, HEADER.to_owned()),
        ("pytest only", vec![], true, format!("{HEADER}{pytest}")),
        (
            "packages in the order given, then pytest",
            vec![package("ccjin", true, true, false), package("empty", false, false, false), package("app", false, true, false)],
            true,
            format!("{HEADER}{both_targets}{app_bins_only}{pytest}"),
        ),
        ("a package at the top", vec![solo], false, format!("{HEADER}{top_package}")),
        ("a folder with a space and a quote", vec![odd], false, format!("{HEADER}{quoted_folder}")),
    ];
    let mut failures = Vec::new();
    for (name, packages, with_pytest, expected) in rows {
        let got = render_check_file(&packages, with_pytest);
        if got != expected {
            failures.push(format!("{name}: got\n{got}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
