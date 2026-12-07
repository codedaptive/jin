use crate::outside_members::outside_members_tests::{app, assert_rows, members, outside_reads, plain, run, workspace, Row, Want};

#[test]
fn outside_members_follows_the_command_words_that_pick_packages() {
    let rows: Vec<Row> = vec![
        ("virtual top: cargo test --workspace at the top", workspace(members), "", run("jin.toml", &["cargo", "test", "--workspace"]), Want::Manifests(vec![])),
        ("--workspace from a member's check", workspace(members), "", run(app, &["cargo", "test", "--workspace"]), Want::Manifests(vec![])),
        ("--all from a member's check", workspace(members), "", run(app, &["cargo", "test", "--all"]), Want::Manifests(vec![])),
        (
            "-p app -p beta: what either takes is not listed",
            workspace(members),
            "",
            run(app, &["cargo", "test", "-p", "app", "-p", "beta"]),
            Want::Manifests(vec!["crates/leaf/Cargo.toml"]),
        ),
        (
            "-p with no value",
            workspace(members),
            "",
            run(app, &["cargo", "test", "-p"]),
            Want::Error("check `example`: -p has no value: fix the command", "", false),
        ),
        (
            "--exclude without --workspace",
            workspace(members),
            "",
            run(app, &["cargo", "test", "--exclude", "beta"]),
            Want::Error("check `example`: --exclude can only be used together with --workspace: fix the command", "", false),
        ),
        (
            "--workspace --exclude beta lists beta and what only it depends on",
            outside_reads(&[], &["ext/lib"], &[("ext/lib", &plain("lib"))]),
            "",
            run(app, &["cargo", "test", "--workspace", "--exclude", "beta"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/lib/Cargo.toml"]),
        ),
        (
            "--all with two excludes, one a glob: a member only beta depends on is listed when excluded too",
            outside_reads(&[], &["crates/solo"], &[("crates/solo", &plain("solo"))]),
            "",
            run(app, &["cargo", "test", "--all", "--exclude=beta", "--exclude", "s*"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/solo/Cargo.toml"]),
        ),
        (
            "--workspace --exclude beta: solo, built, is not listed though only beta depends on it",
            outside_reads(&[], &["crates/solo"], &[("crates/solo", &plain("solo"))]),
            "",
            run(app, &["cargo", "test", "--workspace", "--exclude", "beta"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml"]),
        ),
        (
            "plain --workspace with a member's dependency outside the repository",
            outside_reads(&["../far"], &[], &[]),
            "",
            run(app, &["cargo", "test", "--workspace"]),
            Want::Manifests(vec![]),
        ),
        (
            "--workspace --exclude mid: app, built, depends on mid",
            workspace(members),
            "",
            run(app, &["cargo", "test", "--workspace", "--exclude", "mid"]),
            Want::Manifests(vec![]),
        ),
    ];
    assert_rows(rows);
}
