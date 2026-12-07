use crate::find_package::find_package_tests::{assert_rows, tools, Row};

#[test]
fn find_package_finds_the_package_the_run_names_or_names_the_fix() {
    let top = "jin.toml";
    let run_fix = "name the package with `package`, or fix the command";
    let rows: [Row; 11] = [
        ("-p, from a virtual-workspace top", None, top, &["cargo", "test", "-p", "app"], false, &[], Ok("crates/app")),
        ("--package", None, tools, &["cargo", "test", "--package", "core"], false, &[], Ok("crates/core")),
        (
            "--manifest-path, from a virtual-workspace top",
            None,
            top,
            &["cargo", "test", "--manifest-path", "crates/core/Cargo.toml"],
            false,
            &[],
            Ok("crates/core"),
        ),
        (
            "both, the manifest's package is the one named",
            None,
            top,
            &["cargo", "test", "-p", "app", "--manifest-path", "crates/app/Cargo.toml"],
            false,
            &[],
            Ok("crates/app"),
        ),
        (
            "both, a name in two folders and the manifest of one",
            None,
            top,
            &["cargo", "test", "-p", "twin", "--manifest-path", "new/core/Cargo.toml"],
            false,
            &[],
            Ok("new/core"),
        ),
        (
            "both, the manifest's package is another",
            None,
            top,
            &["cargo", "test", "-p", "core", "--manifest-path", "crates/app/Cargo.toml"],
            false,
            &[],
            Ok("crates/core"),
        ),
        (
            "--manifest-path outside the repository",
            None,
            tools,
            &["cargo", "test", "--manifest-path", "../../x/Cargo.toml"],
            false,
            &[],
            Err((
                format!("check `example`: --manifest-path ../../x/Cargo.toml: the path leaves the repository: {run_fix}"),
                false,
            )),
        ),
        (
            "--manifest-path to the virtual top",
            None,
            top,
            &["cargo", "test", "--manifest-path", "Cargo.toml"],
            false,
            &[],
            Err((
                "check `example`: Cargo.toml has no [package], so the run names no one package: name it with -p or \
                 `package`"
                    .into(),
                false,
            )),
        ),
        (
            "--manifest-path to a manifest with neither [package] nor [workspace]",
            None,
            top,
            &["cargo", "test", "--manifest-path", "tools/odd/Cargo.toml"],
            false,
            &[],
            Err((
                "check `example`: tools/odd/Cargo.toml has neither [package] nor [workspace], so cargo refuses it: fix \
                 the manifest, or name the package with -p or `package`"
                    .into(),
                false,
            )),
        ),
        (
            "--manifest-path that git does not track",
            None,
            top,
            &["cargo", "test", "--manifest-path", "crates/gone/Cargo.toml"],
            false,
            &[],
            Err((
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest"
                    .into(),
                false,
            )),
        ),
        ("the package field wins over -p", Some("core"), tools, &["cargo", "test", "-p", "app"], false, &[], Ok("crates/core")),
    ];
    assert_rows(rows);
}
