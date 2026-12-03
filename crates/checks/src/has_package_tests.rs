use toml::de::DeTable;

use crate::has_package::has_package;

#[test]
fn has_package_is_true_only_for_a_package_table() {
    let rows = [
        ("a [package] table", "[package]\nname = \"app\"\n", true),
        ("no package key", "[workspace]\nmembers = []\n", false),
        ("package not a table", "package = \"x\"\n", false),
    ];
    for (case, text, want) in rows {
        let manifest = DeTable::parse(text).expect("the row's manifest is TOML");
        assert_eq!(has_package(manifest.get_ref()), want, "{case}");
    }
}
