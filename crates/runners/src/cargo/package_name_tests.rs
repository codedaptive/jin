use super::package_name::package_name;

/// (case, manifest text, name expected).
type Row<'a> = (&'a str, &'a str, Option<&'a str>);

#[test]
fn package_name_gives_the_packages_plain_name_or_none_when_unsure() {
    let rows: [Row<'_>; 11] = [
        ("double-quoted name", "[package]\nname = \"root\"\nversion = \"0.1.0\"\n", Some("root")),
        ("single-quoted name", "[package]\nname = 'my-crate_2'\n", Some("my-crate_2")),
        ("name with a comment", "[package]\nname = \"root\" # the root\n", Some("root")),
        (
            "name of a dependency table is not the package's",
            "[package]\nversion = \"1\"\n[dependencies.x]\nname = \"x\"\n",
            None,
        ),
        ("no [package] table", "[workspace]\nmembers = [\"a\"]\n", None),
        ("inherited name", "[package]\nname.workspace = true\n", None),
        ("quoted key", "[package]\n\"name\" = \"root\"\n", None),
        ("top-level dotted key", "package.name = \"root\"\n", None),
        ("an escape in the name", "[package]\nname = \"ro\\u006ft\"\n", None),
        ("an empty name", "[package]\nname = \"\"\n", None),
        ("a multi-line string", "[package]\nname = \"root\"\ndescription = \"\"\"\nx\n\"\"\"\n", None),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, manifest, expected)| {
            let got = package_name(manifest);
            (got.as_deref() != expected).then(|| format!("{case}: gave {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
