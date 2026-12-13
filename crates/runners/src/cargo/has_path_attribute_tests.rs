use super::has_path_attribute::has_path_attribute;

type Row<'a> = (&'a str, &'a str, bool);

#[test]
fn has_path_attribute_distinguishes_attributes_from_other_path_text() {
    let rows: [Row<'_>; 16] = [
        ("module", "#[path = \"../shared/a.rs\"]\nmod a;", true),
        ("compact", "#[path=\"x.rs\"] mod a;", true),
        ("spaced", "#[ path = \"x.rs\"] mod a;", true),
        ("conditional", "#[cfg_attr(unix, path = \"../unix/a.rs\")]\nmod a;", true),
        ("feature", "#[cfg_attr(feature = \"x\", path=\"y.rs\")] mod a;", true),
        ("nested", "#[ cfg_attr (any(unix, windows), path = \"x.rs\")]", true),
        ("inner", "#![path = \"x.rs\"]", false),
        ("binding", "let path = Path::new(\"x\");", false),
        ("argument", "fn f(path: &str) {}", false),
        ("comment", "// path = here", false),
        ("string", "let s = \"path = x\";", false),
        ("field", "#[cfg_attr(test, derive(Debug))] struct S { path: u8 }", false),
        ("after attribute", "#[cfg_attr(test, allow(dead_code))]\nlet path = 1;", false),
        ("rename", "#[serde(rename = \"path\")]", false),
        ("longer name", "let mypath = 2;", false),
        ("not a word", "#[cfg_attr(test, mypath = \"x.rs\")]", false),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, source, expected)| {
            let got = has_path_attribute(source);
            (got != expected).then(|| format!("{case}: gave {got}, expected {expected}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
