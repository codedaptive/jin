use crate::outside_members_tests::{app, assert_rows, check, members, nested, package, run, with, workspace, Row, Want};
use crate::Cover;

#[test]
fn outside_members_lists_the_workspace_members_the_package_does_not_depend_on() {
    let top_package =
        "[package]\nname = \"top\"\n[dependencies]\nmid = { path = \"crates/mid\" }\n[workspace]\nmembers = [\".\", \"crates/*\"]\n";
    let rows: Vec<Row> = vec![
        (
            "members outside the package and its path dependency, sorted",
            workspace(members),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "a path cover works as a package cover",
            workspace(members),
            "",
            check("cargo", Cover::Paths(vec!["crates/app".into()]), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "top package: a member's check never lists the top Cargo.toml",
            workspace(top_package),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "top package: its own check lists the members it does not depend on",
            workspace(top_package),
            "",
            check("cargo", package(), "tests/jin.toml"),
            Want::Manifests(vec!["crates/app/Cargo.toml", "crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        ("runner not cargo", workspace(members), "", check("pytest", package(), app), Want::Manifests(vec![])),
        ("no package above the check file", workspace(members), "", check("cargo", package(), "tools/jin.toml"), Want::Manifests(vec![])),
        (
            "a nested workspace: its other members, not the top's",
            nested(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "tools/ws/a/Cargo.toml"]),
            Want::Manifests(vec!["tools/ws/c/Cargo.toml"]),
        ),
        (
            "a nested workspace under a top package: neither the top's members nor its Cargo.toml",
            nested(top_package),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "tools/ws/a/Cargo.toml"]),
            Want::Manifests(vec!["tools/ws/c/Cargo.toml"]),
        ),
        (
            "a check in a nested workspace, no --manifest-path: its other members, not the top's",
            with(nested(members), "tools/ws/a/tests/jin.toml", ""),
            "",
            run("tools/ws/a/tests/jin.toml", &["cargo", "test"]),
            Want::Manifests(vec!["tools/ws/c/Cargo.toml"]),
        ),
        (
            "a top member's manifest: the top's members, not the nested workspace's",
            nested(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "crates/app/Cargo.toml"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "a member outside the repository",
            workspace("[workspace]\nmembers = [\"../far\"]\n"),
            "",
            check("cargo", package(), app),
            Want::Error(
                "the workspace member `../far` is outside the repository: fix the members list, or write jin.toml by hand",
                "",
                false,
            ),
        ),
        (
            "top Cargo.toml not TOML",
            workspace("[workspace\n"),
            "",
            check("cargo", package(), app),
            Want::Error(
                "Cargo.toml is not valid TOML (",
                "), so the package cover cannot read it: name the paths in covers, or add them with also",
                false,
            ),
        ),
        (
            "top Cargo.toml refused",
            workspace(members),
            "Cargo.toml",
            check("cargo", package(), app),
            Want::Error(
                "Cargo.toml could not be read (refused): check that git can read the repository, then run again",
                "",
                true,
            ),
        ),
    ];
    assert_rows(rows);
}
