use std::collections::BTreeMap;

use crate::cargo_package::CargoPackage;
use crate::render_check_file::render_check_file;

const HEADER: &str = r#"# Checks proposed from this repository's shape. Edit them as the repository needs.
# Each cargo check selects its package by its manifest path: covers = "package" stands for that package, the
# packages it depends on by path, and the files at the top of the repository other than its .md files and its
# jin.toml.
# More in the "Adopting ccjin" section of ccjin's README.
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
        let got = render_check_file(&packages, with_pytest, &BTreeMap::new());
        if got != expected {
            failures.push(format!("{name}: got\n{got}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A row's name, the packages, whether pytest is there, the `also` map, and the whole text expected.
type AlsoRow = (&'static str, Vec<CargoPackage>, bool, BTreeMap<String, Vec<String>>, String);

#[test]
fn render_check_file_writes_each_checks_also_line() {
    let core_unit_also = r#"
[[check]]
id     = "core-unit"
run    = "cargo test --manifest-path crates/core/Cargo.toml --lib"
covers = "package"
level  = "unit"
also   = ["fixtures/a.txt", "data/"]

[[check]]
id     = "core-integration"
run    = "cargo test --manifest-path crates/core/Cargo.toml --test '*'"
covers = "package"
level  = "integration"
"#;
    let core_no_also = r#"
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
    let pytest_also = r#"
# pytest at the top of the repository, covering the whole repository.
[[check]]
id   = "pytest"
run  = "pytest"
also = ["scripts/run.sh"]
"#;
    // The path `a"b\c`, its quote and backslash escaped for the TOML string.
    let escaped = r#"
# pytest at the top of the repository, covering the whole repository.
[[check]]
id   = "pytest"
run  = "pytest"
also = ["a\"b\\c"]
"#;
    // The path `a`, newline, `b`, U+0001, `c`, tab: each control escaped.
    let controls = r#"
# pytest at the top of the repository, covering the whole repository.
[[check]]
id   = "pytest"
run  = "pytest"
also = ["a\nb\u0001c\t"]
"#;
    let pytest_plain = r#"
# pytest at the top of the repository, covering the whole repository.
[[check]]
id  = "pytest"
run = "pytest"
"#;
    let core = || vec![package("core", true, false, true)];
    let map = |entries: &[(&str, &[&str])]| -> BTreeMap<String, Vec<String>> {
        entries.iter().map(|(id, paths)| (id.to_string(), paths.iter().map(|p| p.to_string()).collect())).collect()
    };
    let rows: [AlsoRow; 8] = [
        (
            "one cargo check with also, one without",
            core(),
            false,
            map(&[("core-unit", &["fixtures/a.txt", "data/"])]),
            format!("{HEADER}{core_unit_also}"),
        ),
        ("pytest with also", vec![], true, map(&[("pytest", &["scripts/run.sh"])]), format!("{HEADER}{pytest_also}")),
        ("a path needing escapes", vec![], true, map(&[("pytest", &["a\"b\\c"])]), format!("{HEADER}{escaped}")),
        (
            "a path with control characters",
            vec![],
            true,
            map(&[("pytest", &["a\nb\u{1}c\t"])]),
            format!("{HEADER}{controls}"),
        ),
        (
            "an empty list and an id no check has write nothing",
            core(),
            true,
            map(&[("core-unit", &[]), ("pytest", &[]), ("ghost-unit", &["x"])]),
            format!("{HEADER}{core_no_also}{pytest_plain}"),
        ),
        (
            "cargo and pytest each with also",
            core(),
            true,
            map(&[("core-unit", &["fixtures/a.txt", "data/"]), ("pytest", &["scripts/run.sh"])]),
            format!("{HEADER}{core_unit_also}{pytest_also}"),
        ),
        (
            "cover globs and never-covered paths are left out, the others kept in order",
            core(),
            false,
            map(&[(
                "core-unit",
                &["src/*.rs", "fixtures/a.txt", "a?b", "jin.toml", "data/", "sub/jin.toml", "validation/jin/x", ".jin/r"],
            )]),
            format!("{HEADER}{core_unit_also}"),
        ),
        (
            "a list of only such paths writes no line",
            core(),
            true,
            map(&[("core-unit", &["*", "x?", "jin.toml", "validation/jin"]), ("pytest", &["sub/jin.toml", ".jin"])]),
            format!("{HEADER}{core_no_also}{pytest_plain}"),
        ),
    ];
    let mut failures = Vec::new();
    for (name, packages, with_pytest, also, expected) in rows {
        let got = render_check_file(&packages, with_pytest, &also);
        if got != expected {
            failures.push(format!("{name}: got\n{got}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
