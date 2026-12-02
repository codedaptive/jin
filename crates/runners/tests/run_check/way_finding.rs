use std::collections::BTreeSet;

use super::package_cover::workspace;

#[test]
fn way_finding_reads_names_only_unrelated_workspace_manifests() {
    let (dir, check) = workspace();
    let mut pytest = check.clone();
    pytest.runner = Some("pytest".into());
    let mut root = check.clone();
    root.file = "jin.toml".into();
    let rows = [
        ("cargo member", check, BTreeSet::from(["crates/other/Cargo.toml".to_owned()])),
        ("pytest member", pytest, BTreeSet::new()),
        ("cargo virtual workspace root", root, BTreeSet::new()),
    ];
    let mut failures = Vec::new();
    for (name, check, want) in rows {
        let got = runners::way_finding_reads(&check, &dir.path(""));
        if got.as_ref() != Ok(&want) {
            failures.push(format!("{name}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
