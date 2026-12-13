use super::module_filter::module_filter;

#[test]
fn module_filter_names_each_module_from_the_target_root() {
    let rows = [
        ("cargo/failed_command_tests.rs", Some("cargo::failed_command_tests::")),
        ("write_back_tests.rs", Some("write_back_tests::")),
        ("a/mod.rs", Some("a::")),
        ("a/b/c.rs", Some("a::b::c::")),
        ("mod.rs", None),
        ("a.txt", None),
        ("a//b.rs", None),
        ("a/.rs", None),
    ];
    let wrong: Vec<_> = rows
        .into_iter()
        .filter_map(|(path, expected)| {
            let got = module_filter(path);
            (got.as_deref() != expected).then(|| format!("{path} gave {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
