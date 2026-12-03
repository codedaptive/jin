use crate::nearest_workspace::nearest_workspace;
use crate::test_file::file;
use crate::test_reader::TestReader;

/// A case's name, the top manifest, the folder, and the workspace's folder and its dependency paths, or `None`.
type Row = (&'static str, &'static str, &'static str, Option<(&'static str, Vec<(&'static str, &'static str)>)>);

#[test]
fn nearest_workspace_finds_the_workspace_at_or_above_a_folder() {
    let with_top = |top: &str| TestReader {
        entries: vec![
            file("Cargo.toml", top.as_bytes()),
            file("crates/app/Cargo.toml", b"[package]\nname = \"app\"\n"),
            file("tools/ws/Cargo.toml", b"[workspace]\nmembers = [\"a\"]\n"),
            file("tools/ws/a/Cargo.toml", b"[package]\nname = \"a\"\n"),
        ],
        refused: vec![],
    };
    let top = "[workspace]\nmembers = [\"crates/*\"]\n[workspace.dependencies]\ncore = { path = \"crates/core\" }\nlog = \"0.4\"\n";
    let rows: [Row; 5] = [
        ("a member: the top, with its path dependencies", top, "crates/app", Some((".", vec![("core", "crates/core")]))),
        ("the top itself", top, ".", Some((".", vec![("core", "crates/core")]))),
        ("a nested workspace's member: the nested one", top, "tools/ws/a", Some(("tools/ws", vec![]))),
        ("a nested workspace's own folder", top, "tools/ws", Some(("tools/ws", vec![]))),
        ("no workspace above", "[package]\nname = \"solo\"\n", "crates/app", None),
    ];
    let mut failures = Vec::new();
    for (name, top, folder, expected) in rows {
        let got = nearest_workspace(&with_top(top), folder).map_err(|e| e.to_string());
        let expected = expected.map(|(root, paths)| {
            (root.to_owned(), paths.into_iter().map(|(dep, path)| (dep.to_owned(), path.to_owned())).collect())
        });
        if got != Ok(expected) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
