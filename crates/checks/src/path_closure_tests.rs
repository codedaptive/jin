use crate::path_closure::path_closure;
use crate::test_reader::TestReader;
use crate::EntryKind;

type Entry = (String, EntryKind, Vec<u8>);

fn file(path: &str, text: &str) -> Entry {
    (path.into(), EntryKind::File, text.as_bytes().to_vec())
}

/// A manifest for the package `name` with a path dependency on each of `deps`.
fn package(name: &str, deps: &[&str]) -> String {
    let deps: String = deps.iter().map(|dep| format!("d{dep} = {{ path = \"../{dep}\" }}\n")).collect();
    format!("[package]\nname = \"{name}\"\n[dependencies]\n{deps}")
}

/// A case's name, the entries, the start folders, whether a path outside the repository is passed over, and the
/// expected folders or error message.
type Row = (&'static str, Vec<Entry>, Vec<&'static str>, bool, Result<Vec<&'static str>, &'static str>);

#[test]
fn path_closure_takes_the_starts_and_their_path_dependencies() {
    let rows: Vec<Row> = vec![
        (
            "a chain is followed through",
            vec![
                file("a/Cargo.toml", &package("a", &["b"])),
                file("b/Cargo.toml", &package("b", &["c"])),
                file("c/Cargo.toml", &package("c", &[])),
            ],
            vec!["a"],
            false,
            Ok(vec!["a", "b", "c"]),
        ),
        (
            "a cycle ends",
            vec![file("a/Cargo.toml", &package("a", &["b"])), file("b/Cargo.toml", &package("b", &["a"]))],
            vec!["a"],
            false,
            Ok(vec!["a", "b"]),
        ),
        (
            "two starts, one shared dependency, an unreached package left out",
            vec![
                file("a/Cargo.toml", &package("a", &["s"])),
                file("b/Cargo.toml", &package("b", &["s"])),
                file("s/Cargo.toml", &package("s", &[])),
                file("x/Cargo.toml", &package("x", &[])),
            ],
            vec!["b", "a"],
            false,
            Ok(vec!["a", "b", "s"]),
        ),
        ("no starts", vec![file("a/Cargo.toml", &package("a", &[]))], vec![], false, Ok(vec![])),
        (
            "a start with no Cargo.toml is taken alone",
            vec![file("a/src/lib.rs", "")],
            vec!["a"],
            false,
            Ok(vec!["a"]),
        ),
        (
            "a dependency outside the repository is an error",
            vec![file("a/Cargo.toml", "[package]\nname = \"a\"\n[dependencies]\nfar = { path = \"../../far\" }\n")],
            vec!["a"],
            false,
            Err("the path dependency `far` of a/Cargo.toml is outside the repository: use a path cover, and name it in outside"),
        ),
        (
            "passed over: a dependency outside the repository is neither followed nor taken",
            vec![
                file("a/Cargo.toml", "[package]\nname = \"a\"\n[dependencies]\nfar = { path = \"../../far\" }\nb = { path = \"../b\" }\n"),
                file("b/Cargo.toml", &package("b", &[])),
            ],
            vec!["a"],
            true,
            Ok(vec!["a", "b"]),
        ),
    ];
    let mut failures = Vec::new();
    for (name, entries, starts, pass_over_outside, expected) in rows {
        let got = path_closure(&TestReader { entries, refused: vec![] }, starts.into_iter().map(str::to_owned).collect(), pass_over_outside)
            .map(|folders| folders.into_iter().collect::<Vec<_>>())
            .map_err(|e| e.to_string());
        let expected = expected.map(|folders| folders.into_iter().map(str::to_owned).collect()).map_err(str::to_owned);
        if got != expected {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
