use checks::{Check, Cover, Kind};

use super::path_selects;

fn check(cover: Cover) -> Check {
    Check::new("unit".into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Test, cover)
}

fn paths(items: &[&str]) -> Cover {
    Cover::Paths(items.iter().map(|item| item.to_string()).collect())
}

fn names(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

/// A row: its name, the check, the package paths, the path and whether it selects.
type Row<'a> = (&'a str, Check, &'a [&'a str], &'a str, bool);

#[test]
fn path_selects_when_the_path_reaches_the_cover() {
    let tracked = names(&[
        "crates/api/src/lib.rs",
        "crates/core/src/lib.rs",
        "crates/apx/readme.txt",
        "docs/guide.txt",
        "tools/gen.sh",
        "out/results.xml",
        "Cargo.lock",
    ]);
    let rows: Vec<Row> = vec![
        ("a path inside a covers item", check(paths(&["crates/api"])), &[], "crates/api/src/lib.rs", true),
        ("the covers item itself", check(paths(&["crates/api"])), &[], "crates/api", true),
        ("a folder holding a covers item", check(paths(&["crates/api"])), &[], "crates", true),
        ("a file of also under the path", Check { also: names(&["tools/gen.sh"]), ..check(paths(&["docs"])) }, &[], "tools", true),
        ("a glob item taking in a file under the path", check(paths(&["crates/*/src"])), &[], "crates/core", true),
        ("a path beside the cover", check(paths(&["crates/api"])), &[], "crates/core", false),
        ("part of a folder name", check(paths(&["crates/api"])), &[], "crates/ap", false),
        ("a folder whose name extends the item", check(paths(&["crates/ap"])), &[], "crates/apx", false),
        ("the whole repository, from a folder holding a tracked file", check(Cover::Repository), &[], "docs", true),
        ("the file the check starts", Check { starts: Some("tools/gen.sh".into()), ..check(paths(&["docs"])) }, &[], "tools", true),
        ("a pinning file of the runner", Check { runner: Some("cargo".into()), ..check(paths(&["docs"])) }, &[], "Cargo.lock", true),
        ("no pinning file without a runner", check(paths(&["docs"])), &[], "Cargo.lock", false),
        ("the package paths given", check(Cover::Package(Some("api".into()))), &["crates/api"], "crates", true),
        ("a package given no paths", check(Cover::Package(Some("api".into()))), &[], "crates", false),
        ("package paths are not read for a paths cover", check(paths(&["docs"])), &["crates/api"], "crates", false),
        ("the results file only", Check { results: Some("out/results.xml".into()), ..check(Cover::Repository) }, &[], "out", false),
    ];
    let mut failures = Vec::new();
    for (name, check, package, path, expected) in rows {
        if path_selects(&check, &names(package), &tracked, path) != expected {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

/// A row: its name, the tracked files, the check, the path and whether it selects.
type NeverRow<'a> = (&'a str, &'a [&'a str], Check, &'a str, bool);

#[test]
fn path_selects_never_through_never_covered_paths() {
    let receipts: &[&str] = &["validation/jin/a.json", ".jin/x", "src/lib.rs"];
    let beside: &[&str] = &["validation/jin/a.json", "validation/other.txt"];
    let rows: Vec<NeverRow> = vec![
        ("validation/jin, whole repository", receipts, check(Cover::Repository), "validation/jin", false),
        (".jin/x, whole repository", receipts, check(Cover::Repository), ".jin/x", false),
        ("a folder holding only validation/jin files", receipts, check(Cover::Repository), "validation", false),
        ("a folder holding another file too", beside, check(Cover::Repository), "validation", true),
        ("validation/jin under a covers item", beside, check(paths(&["validation"])), "validation/jin", false),
        ("a covers item reached only through validation/jin", receipts, check(paths(&["validation/jin"])), "validation", false),
        ("a cover of the folder, holding only validation/jin files", receipts, check(paths(&["validation"])), "validation", false),
    ];
    let mut failures = Vec::new();
    for (name, tracked, check, path, expected) in rows {
        if path_selects(&check, &[], &names(tracked), path) != expected {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
