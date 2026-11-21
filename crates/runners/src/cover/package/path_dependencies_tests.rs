use receipts::{CoverEntry, EntryContent};

use super::path_dependencies::path_dependencies;
use super::read_manifest::read_manifest;

fn file(path: &str, text: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: text.as_bytes().to_vec() } }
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

/// A case's name and entries, and the expected folders or error.
type Row = (&'static str, Vec<CoverEntry>, Result<Vec<&'static str>, String>);

#[test]
fn path_dependencies_lists_local_packages_or_names_the_fix() {
    let package = |name: &str| file(&format!("{name}/Cargo.toml"), "[package]\nname = \"x\"\n");
    let fix = "name the paths in covers, or add them with also";
    let rows: [Row; 4] = [
        (
            "dependencies, dev, build and target",
            vec![
                file("crates/app/Cargo.toml", APP_KINDS),
                package("crates/core"),
                package("crates/fixtures"),
                package("crates/unixy"),
                package("tools/gen"),
            ],
            Ok(vec!["crates/core", "crates/fixtures", "crates/unixy", "tools/gen"]),
        ),
        (
            "workspace = true, only one with a path",
            vec![file("Cargo.toml", WORKSPACE), file("crates/app/Cargo.toml", APP_INHERITS), package("crates/core")],
            Ok(vec!["crates/core"]),
        ),
        (
            "a path outside the repository",
            vec![file("crates/app/Cargo.toml", "[dependencies]\nfar = { path = \"../../../far\" }\n")],
            Err("the path dependency `far` of crates/app/Cargo.toml is outside the repository: use a path cover, \
                 and name it in outside"
                .into()),
        ),
        (
            "a path with no manifest",
            vec![file("crates/app/Cargo.toml", "[dependencies]\nghost = { path = \"../ghost\" }\n")],
            Err(format!(
                "the path dependency `ghost` of crates/app/Cargo.toml has no crates/ghost/Cargo.toml git sees: {fix}"
            )),
        ),
    ];
    let mut failures = Vec::new();
    for (name, entries, expected) in rows {
        let manifest = read_manifest(&entries, "crates/app").ok().flatten().expect("the row's app manifest");
        let mut got = path_dependencies(&entries, "crates/app", &manifest);
        if let Ok(found) = &mut got {
            found.sort();
        }
        if got != expected.map(|found| found.into_iter().map(str::to_owned).collect()) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
