use crate::cargo_package::CargoPackage;
use crate::render_check_file::render_check_file;

const HEADER: &str = r#"# Checks proposed from this repository's shape (SPEC-tensile-2026-11-20 s4). Edit them as the repository needs.
# Each cargo check names its package: covers = "package" stands for that package, the packages it depends on by
# path, and the files at the top of the repository (s8).
"#;

fn package(name: &str, lib: bool, bins: bool, integration: bool) -> CargoPackage {
    CargoPackage { name: name.into(), folder: format!("crates/{name}"), lib, bins, integration }
}

#[test]
fn render_check_file_writes_each_packages_checks_then_pytest() {
    let core_lib_and_tests = r#"
[[check]]
id      = "core-unit"
run     = "cargo test -p core --lib"
covers  = "package"
package = "core"
level   = "unit"

[[check]]
id      = "core-integration"
run     = "cargo test -p core --test '*'"
covers  = "package"
package = "core"
level   = "integration"
"#;
    let app_bins_only = r#"
[[check]]
id      = "app-unit"
run     = "cargo test -p app --bins"
covers  = "package"
package = "app"
level   = "unit"
"#;
    let both_targets = r#"
[[check]]
id      = "tn-unit"
run     = "cargo test -p tn --lib --bins"
covers  = "package"
package = "tn"
level   = "unit"
"#;
    let pytest = r#"
# pytest at the top of the repository, covering the whole repository.
[[check]]
id  = "pytest"
run = "pytest"
"#;
    let rows: [(&str, Vec<CargoPackage>, bool, String); 5] = [
        ("lib and integration", vec![package("core", true, false, true)], false, format!("{HEADER}{core_lib_and_tests}")),
        ("bins only, no integration", vec![package("app", false, true, false)], false, format!("{HEADER}{app_bins_only}")),
        ("a package with nothing gives no table", vec![package("empty", false, false, false)], false, HEADER.to_owned()),
        ("pytest only", vec![], true, format!("{HEADER}{pytest}")),
        (
            "packages in the order given, then pytest",
            vec![package("tn", true, true, false), package("empty", false, false, false), package("app", false, true, false)],
            true,
            format!("{HEADER}{both_targets}{app_bins_only}{pytest}"),
        ),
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
