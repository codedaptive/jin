use checks::{Check, Cover, Kind};

use super::select_checks;

fn check(id: &str, file: &str, level: Option<&str>, cover: Cover) -> Check {
    let mut c = Check::new(id.into(), file.into(), vec!["make".into(), "test".into()], Kind::Test, cover);
    c.level = level.map(String::from);
    c
}

fn paths(items: &[&str]) -> Cover {
    Cover::Paths(items.iter().map(|item| item.to_string()).collect())
}

/// Each check's cover set, by id, as the caller's `cover` gives it. `unit`, `lone` and `vj` have `Cover::Repository`,
/// so `cover` is never asked for them; `whole`'s `.` comes back as `None`, the whole repository; `pkg`'s package
/// cannot be resolved.
fn cover_set(check: &Check) -> Result<Option<Vec<String>>, String> {
    let set: Option<&[&str]> = match check.id.as_str() {
        "api" => Some(&["crates/api"]),
        "core" => Some(&["crates/core/src", "docs/core.md"]),
        "other" => Some(&["crates-x"]),
        "sparse" => Some(&["sparse"]),
        "pkg" => return Err("pkgs/Cargo.toml is not in the repository".into()),
        _ => None,
    };
    Ok(set.map(|items| items.iter().map(|item| item.to_string()).collect()))
}

/// A row: its name, the selectors, the level and the ids expected.
type Row<'a> = (&'a str, &'a [&'a str], Option<&'a str>, &'a [&'a str]);

#[test]
fn select_checks_keeps_the_named_checks_in_order() {
    let checks = [
        check("unit", "jin.toml", Some("unit"), Cover::Repository),
        check("api", "crates/api/jin.toml", Some("integration"), paths(&["crates/api"])),
        check("core", "crates/core/jin.toml", Some("unit"), paths(&["crates/core/src"])),
        check("lone", "crates/lone/jin.toml", None, Cover::Repository),
        check("other", "crates-x/jin.toml", None, paths(&["crates-x"])),
        check("whole", "tools/jin.toml", Some("unit"), paths(&["."])),
        check("pkg", "pkgs/jin.toml", None, Cover::Package(None)),
        check("sparse", "ops/jin.toml", None, paths(&["sparse"])),
        check("vj", "validation/jin/jin.toml", None, Cover::Repository),
    ];
    let tracked: Vec<String> = [
        "jin.toml",
        "crates/api/jin.toml",
        "crates/api/src/lib.rs",
        "crates/core/jin.toml",
        "crates/core/src/lib.rs",
        "crates/lone/jin.toml",
        "crates-x/jin.toml",
        "docs/core.md",
        "docs/guide.txt",
        "ops/jin.toml",
        "pkgs/jin.toml",
        "tools/jin.toml",
        "validation/jin/jin.toml",
        // In git's index but not checked out (outside a sparse cone): the index list holds it all the same.
        "sparse/x.rs",
    ]
    .iter()
    .map(|path| path.to_string())
    .collect();
    let all: &[&str] = &["unit", "api", "core", "lone", "other", "whole", "pkg", "sparse", "vj"];
    let rows: [Row; 21] = [
        ("nothing named", &[], None, all),
        ("the top as .", &["."], None, all),
        ("the top as empty", &[""], None, all),
        ("an id", &["api"], None, &["api"]),
        ("an id, not widened by covers", &["core"], None, &["core"]),
        ("two ids, kept in check order", &["core", "unit"], None, &["unit", "core"]),
        ("a folder holding checks and covers", &["crates"], None, &["api", "core", "lone", "whole", "pkg"]),
        ("a folder with a slash", &["crates/"], None, &["api", "core", "lone", "whole", "pkg"]),
        ("a check's own folder", &["crates/api"], None, &["api", "whole", "pkg"]),
        ("a path inside covers", &["crates/core/src/lib.rs"], None, &["core", "whole", "pkg"]),
        ("a path inside also", &["docs/core.md"], None, &["core", "whole", "pkg"]),
        ("a folder holding a file of also", &["docs"], None, &["core", "whole", "pkg"]),
        ("no covers, declared elsewhere", &["docs/guide.txt"], None, &["whole", "pkg"]),
        ("a folder holding only its jin.toml: its declared check and an unresolvable package", &["crates/lone"], None, &["lone", "pkg"]),
        ("a path git does not track", &["crates/missing"], None, &[]),
        ("a name that is no id or path", &["nope"], None, &[]),
        ("part of a folder name", &["crates/ap"], None, &[]),
        ("a tracked path not checked out", &["sparse/x.rs"], None, &["whole", "pkg", "sparse"]),
        ("a never-covered folder: its declared check and an unresolvable package", &["validation/jin"], None, &["pkg", "vj"]),
        ("a level", &[], Some("unit"), &["unit", "core", "whole"]),
        ("a path and a level", &["crates"], Some("unit"), &["core", "whole"]),
    ];
    for (name, selectors, level, expected) in rows {
        let selectors: Vec<String> = selectors.iter().map(|s| s.to_string()).collect();
        let selected = select_checks(&checks, &selectors, level, &tracked, &cover_set);
        let got: Vec<&str> = selected.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(got, expected, "{name}");
    }
}
