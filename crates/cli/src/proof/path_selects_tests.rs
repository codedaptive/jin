use super::path_selects;

/// A row: its name, the cover set (`None` the whole repository), the path and whether it selects.
type Row<'a> = (&'a str, Option<&'a [&'a str]>, &'a str, bool);

#[test]
fn path_selects_when_the_path_reaches_the_cover_set() {
    let tracked: Vec<String> = [
        "crates/api/src/lib.rs",
        "crates/core/src/lib.rs",
        "crates/apx/readme.txt",
        "docs/guide.txt",
        "tools/gen.sh",
    ]
    .iter()
    .map(|path| path.to_string())
    .collect();
    let rows: [Row; 9] = [
        ("a path inside a covers item", Some(&["crates/api"]), "crates/api/src/lib.rs", true),
        ("the covers item itself", Some(&["crates/api"]), "crates/api", true),
        ("a folder holding a covers item", Some(&["crates/api"]), "crates", true),
        ("a file of also under the path", Some(&["docs", "tools/gen.sh"]), "tools", true),
        ("a glob item taking in a file under the path", Some(&["crates/*/src"]), "crates/core", true),
        ("a path beside the cover", Some(&["crates/api"]), "crates/core", false),
        ("part of a folder name", Some(&["crates/api"]), "crates/ap", false),
        ("a folder whose name extends the item", Some(&["crates/ap"]), "crates/apx", false),
        ("the whole repository, from a folder holding a tracked file", None, "docs", true),
    ];
    for (name, cover, path, expected) in rows {
        let cover: Option<Vec<String>> = cover.map(|items| items.iter().map(|item| item.to_string()).collect());
        assert_eq!(path_selects(cover.as_deref(), &tracked, path), expected, "{name}");
    }
}

/// A row: its name, the tracked files, the cover set (`None` the whole repository), the path and whether it selects.
type NeverRow<'a> = (&'a str, &'a [&'a str], Option<&'a [&'a str]>, &'a str, bool);

#[test]
fn path_selects_never_through_never_covered_paths() {
    let receipts: &[&str] = &["validation/jin/a.json", ".jin/x", "src/lib.rs"];
    let beside: &[&str] = &["validation/jin/a.json", "validation/other.txt"];
    let rows: [NeverRow; 7] = [
        ("validation/jin, whole repository", receipts, None, "validation/jin", false),
        (".jin/x, whole repository", receipts, None, ".jin/x", false),
        ("a folder holding only validation/jin files", receipts, None, "validation", false),
        ("a folder holding another file too", beside, None, "validation", true),
        ("validation/jin under a covers item", beside, Some(&["validation"]), "validation/jin", false),
        ("a covers item reached only through validation/jin", receipts, Some(&["validation/jin"]), "validation", false),
        ("a cover of the folder, holding only validation/jin files", receipts, Some(&["validation"]), "validation", false),
    ];
    for (name, tracked, cover, path, expected) in rows {
        let tracked: Vec<String> = tracked.iter().map(|file| file.to_string()).collect();
        let cover: Option<Vec<String>> = cover.map(|items| items.iter().map(|item| item.to_string()).collect());
        assert_eq!(path_selects(cover.as_deref(), &tracked, path), expected, "{name}");
    }
}
