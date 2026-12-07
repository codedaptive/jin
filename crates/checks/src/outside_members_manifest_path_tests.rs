use crate::outside_members::outside_members_tests::{app, assert_rows, check, file, members, run, with, workspace, Row, Want};
use crate::{Check, Cover};

#[test]
fn outside_members_follows_the_manifest_path_or_names_the_fix() {
    let rows: Vec<Row> = vec![
        (
            "empty: --manifest-path naming a manifest with no [package]",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "Cargo.toml"]),
            Want::Manifests(vec![]),
        ),
        (
            "--manifest-path git does not track",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "crates/gone/Cargo.toml"]),
            Want::Error(
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest",
                "",
                false,
            ),
        ),
        (
            "--manifest-path outside the repository",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "../elsewhere/Cargo.toml"]),
            Want::Error("check `example`: --manifest-path ../elsewhere/Cargo.toml: the path leaves the repository: fix the command", "", false),
        ),
        (
            "--manifest-path naming a manifest with neither table, in a workspace",
            with(workspace(members), "crates/odd/Cargo.toml", "[dependencies]\n"),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "crates/odd/Cargo.toml"]),
            Want::Error(
                "check `example`: crates/odd/Cargo.toml has neither [package] nor [workspace], so cargo refuses it: fix the \
                 manifest, or name the package with -p or `package`",
                "",
                false,
            ),
        ),
        (
            "--manifest-path naming a manifest with neither table, no workspace above",
            vec![file("odd/Cargo.toml", "[dependencies]\n")],
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "odd/Cargo.toml"]),
            Want::Error(
                "check `example`: odd/Cargo.toml has neither [package] nor [workspace], so cargo refuses it: fix the \
                 manifest, or name the package with -p or `package`",
                "",
                false,
            ),
        ),
        (
            "--workspace --exclude beta with a --manifest-path git does not track",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "--workspace", "--exclude", "beta", "--manifest-path", "crates/gone/Cargo.toml"]),
            Want::Error(
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest",
                "",
                false,
            ),
        ),
        (
            "-p app -p beta with a --manifest-path outside the repository",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "-p", "app", "-p", "beta", "--manifest-path", "../elsewhere/Cargo.toml"]),
            Want::Error("check `example`: --manifest-path ../elsewhere/Cargo.toml: the path leaves the repository: fix the command", "", false),
        ),
        (
            "-p app with a --manifest-path git does not track",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "-p", "app", "--manifest-path", "crates/gone/Cargo.toml"]),
            Want::Error(
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest",
                "",
                false,
            ),
        ),
        (
            "a package cover with a --manifest-path git does not track",
            workspace(members),
            "",
            Check { run: ["cargo", "test", "--manifest-path", "../../gone/Cargo.toml"].map(str::to_owned).to_vec(), ..check("cargo", Cover::Package(Some("app".into())), app) },
            Want::Error(
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest",
                "",
                false,
            ),
        ),
    ];
    assert_rows(rows);
}
