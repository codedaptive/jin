use crate::outside_members::outside_members_tests::{app, assert_rows, check, members, package, plain, run, with, workspace, Row, Want};

#[test]
fn outside_members_finds_a_named_package_or_names_the_fix() {
    let rows: Vec<Row> = vec![
        (
            "a name in two folders",
            with(workspace(members), "crates/dup/Cargo.toml", &plain("app")),
            "",
            run(app, &["cargo", "test", "-p", "app"]),
            Want::Error(
                "the package `app` is in both crates/app/Cargo.toml and crates/dup/Cargo.toml: name the paths in covers, or add \
                 them with also",
                "",
                false,
            ),
        ),
        (
            "-p naming no package",
            workspace(members),
            "",
            run(app, &["cargo", "test", "-p", "gone"]),
            Want::Error("no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also", "", false),
        ),
        (
            "a name in two folders while a manifest is unparsable",
            with(with(workspace(members), "crates/dup/Cargo.toml", &plain("app")), "fixtures/broken/Cargo.toml", "[package\n"),
            "",
            run(app, &["cargo", "test", "-p", "app"]),
            Want::Error(
                "the package `app` is in both crates/app/Cargo.toml and crates/dup/Cargo.toml, and \
                 fixtures/broken/Cargo.toml is not valid TOML (",
                "), so the package cover cannot read it: fix them, or name the paths in covers, or add them with also",
                false,
            ),
        ),
        (
            "a name in one folder while a manifest is unparsable",
            with(workspace(members), "fixtures/broken/Cargo.toml", "[package\n"),
            "",
            run(app, &["cargo", "test", "-p", "app"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "an unparseable manifest met finding the package",
            with(workspace(members), "crates/app/Cargo.toml", "[package\n"),
            "",
            check("cargo", package(), app),
            Want::Error(
                "crates/app/Cargo.toml is not valid TOML (",
                "), so the package cover cannot read it: name the paths in covers, or add them with also",
                false,
            ),
        ),
        (
            "a name in no readable manifest while one is unparseable",
            with(workspace(members), "crates/leaf/Cargo.toml", "[package\n"),
            "",
            run(app, &["cargo", "test", "-p", "gone"]),
            Want::Error(
                "no readable Cargo.toml names the package `gone`, and crates/leaf/Cargo.toml is not valid TOML (",
                "), so the package cover cannot read it: fix them, or name the paths in covers, or add them with also",
                false,
            ),
        ),
        (
            "a read failure finding the package",
            workspace(members),
            "crates/app/Cargo.toml",
            check("cargo", package(), app),
            Want::Error(
                "crates/app/Cargo.toml could not be read (refused): check that git can read the repository, then run again",
                "",
                true,
            ),
        ),
    ];
    assert_rows(rows);
}
