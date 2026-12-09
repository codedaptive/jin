use toml::de::DeTable;

use crate::top::Top;

/// A case's name, the top `Cargo.toml`, and the expected package flag, members and exclude.
type Row = (&'static str, &'static str, bool, Vec<&'static str>, Vec<&'static str>);

#[test]
fn from_manifest_reads_the_package_table_and_the_workspace_string_lists() {
    let rows: [Row; 4] = [
        ("package table", "[package]\nname = \"solo\"\n", true, vec![], vec![]),
        ("package not a table", "package = \"solo\"\n", false, vec![], vec![]),
        (
            "members and exclude, string items only",
            "[workspace]\nmembers = [\"crates/*\", 3, \"tools/gen\"]\nexclude = [true, \"crates/skip\"]\n",
            false,
            vec!["crates/*", "tools/gen"],
            vec!["crates/skip"],
        ),
        ("package with a workspace lacking lists", "[package]\nname = \"top\"\n[workspace]\n", true, vec![], vec![]),
    ];
    let mut failures = Vec::new();
    for (name, text, package, members, exclude) in rows {
        let Ok(table) = DeTable::parse(text) else {
            failures.push(format!("{name}: the row's TOML does not parse"));
            continue;
        };
        let got = Top::from_manifest(table.get_ref());
        if got.package != package || got.members != members || got.exclude != exclude {
            failures.push(format!("{name}: got {} {:?} {:?}", got.package, got.members, got.exclude));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
