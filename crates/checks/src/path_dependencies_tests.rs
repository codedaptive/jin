use crate::path_dependencies::path_dependencies;
use crate::read_manifest::read_manifest;
use crate::test_reader::TestReader;
use crate::EntryKind;

type Entry = (String, EntryKind, Vec<u8>);

fn file(path: &str, text: &str) -> Entry {
    (path.into(), EntryKind::File, text.as_bytes().to_vec())
}

const APP_KINDS: &str = r#"
[package]
name = "app"
[dependencies]
core = { path = "../core" }
serde = "1"
serde_json = { version = "1" }
[dev-dependencies]
fixtures = { path = "../fixtures" }
[build-dependencies]
gen = { path = "../../tools/gen" }
[target.'cfg(unix)'.dependencies]
unixy = { path = "../unixy" }
"#;

const WORKSPACE: &str = r#"
[workspace]
members = ["crates/*"]
[workspace.dependencies]
core = { path = "crates/core" }
log = { version = "0.4" }
serde = "1"
"#;

const APP_INHERITS: &str = r#"
[package]
name = "app"
[dependencies]
core = { workspace = true }
log = { workspace = true }
serde = { workspace = true }
"#;

/// A case's name and entries, whether a path outside the repository is passed over, and the expected folders or error.
type Row = (&'static str, Vec<Entry>, bool, Result<Vec<&'static str>, String>);

#[test]
fn path_dependencies_lists_local_packages_or_names_the_fix() {
    let package = |name: &str| file(&format!("{name}/Cargo.toml"), "[package]\nname = \"x\"\n");
    let fix = "name the paths in covers, or add them with also";
    let rows: [Row; 6] = [
        (
            "dependencies, dev, build and target",
            vec![
                file("crates/app/Cargo.toml", APP_KINDS),
                package("crates/core"),
                package("crates/fixtures"),
                package("crates/unixy"),
                package("tools/gen"),
            ],
            false,
            Ok(vec!["crates/core", "crates/fixtures", "crates/unixy", "tools/gen"]),
        ),
        (
            "workspace = true, only one with a path",
            vec![file("Cargo.toml", WORKSPACE), file("crates/app/Cargo.toml", APP_INHERITS), package("crates/core")],
            false,
            Ok(vec!["crates/core"]),
        ),
        (
            "a path outside the repository",
            vec![file("crates/app/Cargo.toml", "[dependencies]\nfar = { path = \"../../../far\" }\n")],
            false,
            Err("the path dependency `far` of crates/app/Cargo.toml is outside the repository: use a path cover, \
                 and name it in outside"
                .into()),
        ),
        (
            "a path outside the repository passed over, the next one kept",
            vec![
                file("crates/app/Cargo.toml", "[dependencies]\nfar = { path = \"../../../far\" }\nroot = { path = \"/far\" }\ncore = { path = \"../core\" }\n"),
                package("crates/core"),
            ],
            true,
            Ok(vec!["crates/core"]),
        ),
        (
            "a path with no manifest",
            vec![file("crates/app/Cargo.toml", "[dependencies]\nghost = { path = \"../ghost\" }\n")],
            true,
            Err(format!(
                "the path dependency `ghost` of crates/app/Cargo.toml has no crates/ghost/Cargo.toml git sees: {fix}"
            )),
        ),
        (
            "a path to the top",
            vec![
                file("Cargo.toml", "[package]\nname = \"top\"\n"),
                file("crates/app/Cargo.toml", "[dependencies]\ntop = { path = \"../..\" }\n"),
            ],
            false,
            Ok(vec!["."]),
        ),
    ];
    let mut failures = Vec::new();
    for (name, entries, pass_over_outside, expected) in rows {
        let reader = TestReader { entries, refused: vec![] };
        let got = read_manifest(&reader, "crates/app", |manifest| path_dependencies(&reader, "crates/app", manifest, pass_over_outside));
        let mut got = got.ok().flatten().expect("the row's app manifest").map_err(|e| e.to_string());
        if let Ok(found) = &mut got {
            found.sort();
        }
        if got != expected.map(|found| found.into_iter().map(str::to_owned).collect()) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
