use super::lib_path::lib_path;

type Row<'a> = (&'a str, &'a str, Option<Option<&'a str>>);

#[test]
fn lib_path_reads_only_a_plain_library_path() {
    let rows: [Row<'_>; 13] = [
        ("no lib", "[[bin]]\npath = 'tool.rs'", Some(None)),
        ("no path", "[lib]\nname = 'core'", Some(None)),
        ("double quotes", "[lib]\npath = \"src/core.rs\"", Some(Some("src/core.rs"))),
        ("single quotes", "[lib]\npath = 'shared/lib.rs'", Some(Some("shared/lib.rs"))),
        ("parent within package", "[lib]\npath = \"src/../lib.rs\"", Some(Some("src/../lib.rs"))),
        ("parent outside package", "[lib]\npath = \"../x/lib.rs\"", Some(Some("../x/lib.rs"))),
        ("unreadable header", "[\"lib\"]\npath = 'x.rs'", None),
        ("not a string", "[lib]\npath = 1", None),
        ("backslash", "[lib]\npath = 'src\\core.rs'", None),
        ("quoted key", "[lib]\n\"path\" = 'x.rs'", None),
        ("dotted key", "[lib]\npath.x = 'x.rs'", None),
        ("top-level dotted key", "lib.path = 'x.rs'", None),
        ("inline table", "lib = { path = 'x.rs' }", None),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, manifest, expected)| {
            let got = lib_path(manifest);
            (got.as_ref().map(|path| path.as_deref()) != expected)
                .then(|| format!("{case}: gave {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
