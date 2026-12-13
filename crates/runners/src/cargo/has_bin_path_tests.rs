use super::has_bin_path::has_bin_path;

#[test]
fn has_bin_path_includes_inline_binaries_and_uncertain_manifests() {
    let rows = [
        ("[package]\nname = \"adder\"", false),
        ("[[bin]]\nname = \"t\"\npath = \"tools/t.rs\"\n", true),
        ("[[bin]]\nname = \"t\"\n", false),
        ("bin = [{ name = \"t\", path = \"x.rs\" }]", true),
        ("'bin' = []", true),
        ("\"bin\" = []", true),
        ("description = \"\"\"text\"\"\"", true),
        ("[lib]\npath = \"x.rs\"", false),
    ];
    let wrong: Vec<_> = rows
        .into_iter()
        .filter_map(|(manifest, expected)| {
            let got = has_bin_path(manifest);
            (got != expected).then(|| format!("{manifest:?} gave {got}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
