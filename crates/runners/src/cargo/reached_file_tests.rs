use super::reached_file::reached_file;
use super::reached::Reached::{Src, Test};

#[test]
fn reached_file_places_rust_files_at_the_first_source_or_test_root() {
    let rows = [
        ("src/lib.rs", Some(Src { root: "src", filter: None, bin: false })),
        ("src/main.rs", Some(Src { root: "src", filter: None, bin: true })),
        ("src/bin/tool.rs", Some(Src { root: "src", filter: None, bin: true })),
        ("crates/k/src/bin/t/main.rs", Some(Src { root: "crates/k/src", filter: None, bin: true })),
        ("src/bin.rs", Some(Src { root: "src", filter: Some("bin::".into()), bin: false })),
        ("src/a/mod.rs", Some(Src { root: "src", filter: Some("a::".into()), bin: false })),
        ("src/tests/x.rs", Some(Src { root: "src", filter: Some("tests::x::".into()), bin: false })),
        ("tests/x.rs", Some(Test { target: "x", root: "tests/x", filter: None })),
        ("tests/x/main.rs", Some(Test { target: "x", root: "tests/x", filter: None })),
        ("tests/it/a.rs", Some(Test { target: "it", root: "tests/it", filter: Some("a::".into()) })),
        (
            "crates/k/tests/it/src/a.rs",
            Some(Test { target: "it", root: "crates/k/tests/it", filter: Some("src::a::".into()) }),
        ),
        ("tests/common/mod.rs", None),
        ("tests/it/a.txt", None),
        ("src/a.txt", None),
        ("build.rs", None),
        ("src.rs", None),
        ("tests/", None),
    ];
    let wrong: Vec<_> = rows
        .into_iter()
        .filter_map(|(file, expected)| {
            let got = reached_file(file, &|root| ["tests/it", "crates/k/tests/it"].contains(&root));
            (got != expected).then(|| format!("{file} gave {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
