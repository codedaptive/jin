// codechi:test zut
use super::left_out_lines::left_out_lines;

#[test]
fn names_roots_in_order_then_only_exact_manifest_names_in_path_order() {
    for (roots, paths, expected) in [
        (vec!["swift:z", "rs:a"], vec!["Package.swift", "Cargo.toml"], vec![
            "swift:z was not listed: this folder leaves it out; run init in a checkout that holds it to list it",
            "rs:a was not listed: this folder leaves it out; run init in a checkout that holds it to list it",
            "Cargo.toml is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it",
            "Package.swift is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it",
        ]),
        (vec![], vec!["z/Cargo.toml", "a/b/Package.swift"], vec![
            "a/b/Package.swift is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it",
            "z/Cargo.toml is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it",
        ]),
        (vec![], vec!["zone/NotCargo.toml", "x/Cargo.toml.bak", "Package.swift/file"], vec![]),
        (vec![], vec![], vec![]),
    ] {
        let roots: Vec<_> = roots.into_iter().map(String::from).collect();
        let paths = paths.into_iter().map(String::from).collect();
        assert_eq!(left_out_lines(&roots, &paths), expected, "{roots:?} {paths:?}");
    }
}
