use super::package_lib::package_lib;

/// (case, manifest text, whether src/lib.rs exists, answer expected).
type Row<'a> = (&'a str, Option<&'a str>, bool, Option<bool>);

const PACKAGE: &str = "[package]\nname = \"p\"\nversion = \"0.1.0\"\n";

#[test]
fn package_lib_says_whether_the_package_has_a_library_or_none_when_unsure() {
    let lib_table = format!("{PACKAGE}\n[lib]\nname = \"core\"\n");
    let lib_path = format!("{PACKAGE}\n[lib]\npath = \"src/core.rs\"\n");
    let root_workspace = format!("{PACKAGE}\n[workspace]\nmembers = [\"adder\"]\n");
    let workspace_deps = format!("{PACKAGE}\n[workspace.dependencies]\nserde = \"1\"\n");
    let no_autolib = format!("{PACKAGE}autolib = false\n");
    let no_autolib_lib_table = format!("{no_autolib}[lib]\n");
    let autolib_true = format!("{PACKAGE}autolib = true # the default\n");
    let autolib_odd = format!("{PACKAGE}autolib = \"no\"\n");
    let autolib_quoted = format!("{PACKAGE}\"autolib\" = false\n");
    let autolib_elsewhere = format!("{PACKAGE}\n[package.metadata.x]\nautolib = false\n");
    let bins = format!("{PACKAGE}\n[[bin]]\nname = \"tool\"\n");
    let multi_line = format!("{PACKAGE}description = \"\"\"\n[lib]\n\"\"\"\n");
    let array_line = "[package]\nname = \"p\"\nkeywords = [\n[\"a\"],\n]\n";
    let rows: [Row<'_>; 21] = [
        ("no manifest", None, true, None),
        ("virtual workspace", Some("[workspace]\nmembers = [\"a\"]\n"), true, None),
        ("src/lib.rs found", Some(PACKAGE), true, Some(true)),
        ("no src/lib.rs", Some(PACKAGE), false, Some(false)),
        ("a [lib] table", Some(&lib_table), false, Some(true)),
        ("a [lib] table with a path", Some(&lib_path), true, Some(true)),
        ("quoted path key", Some("[package]\n[lib]\n\"path\" = \"x.rs\"\n"), false, None),
        ("a package root that is also a workspace", Some(&root_workspace), true, None),
        ("a package root with a [workspace.dependencies] table", Some(&workspace_deps), false, None),
        ("a top-level workspace key", Some("workspace.members = [\"a\"]\n[package]\nname = \"p\"\n"), false, None),
        ("autolib = false", Some(&no_autolib), true, Some(false)),
        ("autolib = false with a [lib] table", Some(&no_autolib_lib_table), true, Some(true)),
        ("autolib = true", Some(&autolib_true), true, Some(true)),
        ("autolib not a boolean", Some(&autolib_odd), true, None),
        ("autolib quoted", Some(&autolib_quoted), true, None),
        ("autolib in another table", Some(&autolib_elsewhere), true, Some(true)),
        ("a [[bin]] table", Some(&bins), false, Some(false)),
        ("a [lib] header in a comment", Some("[package] # [lib]\nname = \"p\"\n"), false, Some(false)),
        ("a multi-line string", Some(&multi_line), false, None),
        ("an array's continuation", Some(array_line), false, None),
        ("a top-level dotted key", Some("lib.path = \"x.rs\"\n[package]\nname = \"p\"\n"), false, None),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, manifest, lib_rs, expected)| {
            let got = package_lib(manifest, lib_rs);
            (got != expected).then(|| format!("{case}: gave {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
