use crate::find_package::find_package_tests::{assert_rows, tools, Row, PLAIN};

#[test]
fn find_package_finds_the_named_or_nearest_package_or_names_the_fix() {
    let fix = "name the paths in covers, or add them with also";
    let read_fix = "check that git can read the repository, then run again";
    let app_test = "crates/app/tests/jin.toml";
    let rows: [Row; 9] = [
        ("named core, from anywhere", Some("core"), tools, PLAIN, false, &[], Ok("crates/core")),
        ("nearest, from a subfolder of the package", None, app_test, PLAIN, false, &[], Ok("crates/app")),
        (
            "named, in no manifest",
            Some("gone"),
            tools,
            PLAIN,
            false,
            &[],
            Err((format!("no Cargo.toml git sees has a package named `gone`: {fix}"), false)),
        ),
        (
            "named, in two folders",
            Some("twin"),
            tools,
            PLAIN,
            false,
            &[],
            Err((format!("the package `twin` is in both new/core/Cargo.toml and old/core/Cargo.toml: {fix}"), false)),
        ),
        (
            "named, in two folders, and a manifest unreadable",
            Some("twin"),
            tools,
            PLAIN,
            true,
            &[],
            Err((
                format!(
                    "the package `twin` is in both new/core/Cargo.toml and old/core/Cargo.toml, and \
                     crates/broken/Cargo.toml is not UTF-8, so the package cover cannot read it: fix them, or {fix}"
                ),
                false,
            )),
        ),
        (
            "nearest, only a workspace above",
            None,
            tools,
            PLAIN,
            false,
            &[],
            Err((
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p \
                 or --manifest-path, or use a path cover"
                    .into(),
                false,
            )),
        ),
        ("named, an unrelated unreadable manifest skipped", Some("app"), tools, PLAIN, true, &[], Ok("crates/app")),
        (
            "named, its own manifest unreadable",
            Some("broken"),
            tools,
            PLAIN,
            true,
            &[],
            Err((
                format!(
                    "no readable Cargo.toml names the package `broken`, and crates/broken/Cargo.toml is not UTF-8, so \
                     the package cover cannot read it: fix them, or {fix}"
                ),
                false,
            )),
        ),
        (
            "named, a manifest git could not read",
            Some("app"),
            tools,
            PLAIN,
            false,
            &["crates/core/Cargo.toml"],
            Err((format!("crates/core/Cargo.toml could not be read (refused): {read_fix}"), true)),
        ),
    ];
    assert_rows(rows);
}
