use crate::outside_members::outside_members_tests::{app, assert_rows, check, file, package, plain, run, Row, Want};
use crate::{Check, Cover};

#[test]
fn outside_members_with_no_workspace_lists_nothing_or_names_the_fix() {
    let rows: Vec<Row> = vec![
        (
            "no workspace in the top",
            vec![file("Cargo.toml", "[package]\nname = \"solo\"\n")],
            "",
            check("cargo", package(), "tests/jin.toml"),
            Want::Manifests(vec![]),
        ),
        (
            "no top Cargo.toml",
            vec![file("crates/app/Cargo.toml", "[package]\nname = \"app\"\n")],
            "",
            check("cargo", package(), app),
            Want::Manifests(vec![]),
        ),
        (
            "a check under a folder with no workspace above it",
            vec![file("Cargo.toml", &plain("solo")), file("crates/app/Cargo.toml", &plain("app"))],
            "",
            check("cargo", package(), app),
            Want::Manifests(vec![]),
        ),
        (
            "no workspace: -p naming no package",
            vec![file("crates/app/Cargo.toml", &plain("app")), file(app, "")],
            "",
            run(app, &["cargo", "test", "-p", "gone"]),
            Want::Error("no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also", "", false),
        ),
        (
            "no workspace: --exclude without --workspace",
            vec![file("crates/app/Cargo.toml", &plain("app")), file(app, "")],
            "",
            run(app, &["cargo", "test", "--exclude", "mid"]),
            Want::Error("check `example`: --exclude can only be used together with --workspace: fix the command", "", false),
        ),
        (
            "no workspace: -p with no value",
            vec![file("crates/app/Cargo.toml", &plain("app")), file(app, "")],
            "",
            run(app, &["cargo", "test", "-p"]),
            Want::Error("check `example`: -p has no value: fix the command", "", false),
        ),
        (
            "no workspace: no package above the check file",
            vec![file("crates/app/Cargo.toml", &plain("app"))],
            "",
            run("tools/jin.toml", &["cargo", "test"]),
            Want::Error(
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover",
                "",
                false,
            ),
        ),
        (
            "no workspace: -p naming a package elsewhere, none above the check file",
            vec![file("crates/app/Cargo.toml", &plain("app"))],
            "",
            run("tools/jin.toml", &["cargo", "test", "-p", "app"]),
            Want::Error(
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover",
                "",
                false,
            ),
        ),
        (
            "no workspace: a package cover naming a package elsewhere, none above the check file",
            vec![file("crates/app/Cargo.toml", &plain("app"))],
            "",
            Check { cover: Cover::Package(Some("app".into())), ..run("tools/jin.toml", &["cargo", "test"]) },
            Want::Error(
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover",
                "",
                false,
            ),
        ),
        (
            "no workspace: --workspace with no package above the check file",
            vec![file("crates/app/Cargo.toml", &plain("app"))],
            "",
            run("tools/jin.toml", &["cargo", "test", "--workspace"]),
            Want::Error(
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover",
                "",
                false,
            ),
        ),
        (
            "no workspace: --workspace in a plain package",
            vec![file("crates/app/Cargo.toml", &plain("app")), file(app, "")],
            "",
            run(app, &["cargo", "test", "--workspace"]),
            Want::Manifests(vec![]),
        ),
    ];
    assert_rows(rows);
}
