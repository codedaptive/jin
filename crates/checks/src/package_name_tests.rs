use toml::de::DeTable;

use crate::package_name::package_name;

#[test]
fn package_name_reads_a_string_name_under_package() {
    let rows: [(&str, &str, Option<&str>); 4] = [
        ("a name", "[package]\nname = \"app\"\n", Some("app")),
        ("no [package]", "[workspace]\nmembers = []\n", None),
        ("no name", "[package]\nversion = \"1.0.0\"\n", None),
        ("a name that is not a string", "[package]\nname = 3\n", None),
    ];
    for (case, text, expected) in rows {
        let manifest = DeTable::parse(text).expect("the row's manifest is TOML");
        assert_eq!(package_name(manifest.get_ref()), expected, "{case}");
    }
}
