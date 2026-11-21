use super::join_path::join_path;

#[test]
fn join_path_resolves_dots_and_refuses_to_climb_above_the_top() {
    let rows = [
        ("crates/app", "../core", Some("crates/core")),
        ("crates/app", "./sub/", Some("crates/app/sub")),
        ("crates/app", "../..", Some("")),
        ("", "crates/core", Some("crates/core")),
        ("", ".", Some("")),
        ("crates/app", "../../..", None),
        ("", "../sibling", None),
        ("crates/app", "/abs/core", None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(folder, relative, want)| join_path(folder, relative).as_deref() != *want)
        .map(|(folder, relative, want)| format!("{folder:?} + {relative:?}: want {want:?}"))
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
