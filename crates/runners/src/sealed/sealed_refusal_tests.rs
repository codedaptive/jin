use std::collections::BTreeMap;

use receipts::{CoverEntry, EntryContent};

use super::sealed_refusal::sealed_refusal;

fn file(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: b"x".to_vec() } }
}

fn link(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::Link { target: "a.txt".into() } }
}

fn repository(path: &str, uncommitted: &[u8]) -> CoverEntry {
    CoverEntry {
        path: path.into(),
        content: EntryContent::Submodule { commit: "0123abcd".into(), uncommitted: uncommitted.to_vec() },
    }
}

#[test]
fn sealed_refusal_names_the_first_entry_with_changes_by_path() {
    let declared = ["vendor/lib", "zeta", "alpha", "a/dirty", "b/dirty", "a/clean", "b/clean"];
    let gitlinks: BTreeMap<String, String> =
        declared.iter().map(|path| (path.to_string(), "0123abcd".to_string())).collect();
    let cases: [(&str, Vec<CoverEntry>, Option<&str>); 10] = [
        ("no entries", vec![], None),
        ("files and links", vec![file("a.txt"), link("b"), file("src/c.rs")], None),
        (
            "declared dirty",
            vec![file("a.txt"), repository("vendor/lib", b"diff --git a/x b/x\n")],
            Some("the submodule vendor/lib has changes not yet committed: save them first"),
        ),
        (
            "nested dirty",
            vec![repository("nested", b"a.txt\0")],
            Some("the nested repository nested has changes not yet committed: save them first"),
        ),
        ("declared clean", vec![repository("vendor/lib", b""), file("z.txt")], None),
        ("nested clean", vec![repository("nested", b""), file("z.txt")], None),
        (
            "two dirty, first by path whatever the list order",
            vec![repository("zeta", b"z"), repository("alpha", b"a")],
            Some("the submodule alpha has changes not yet committed: save them first"),
        ),
        (
            "a dirty one after a clean one in path order",
            vec![repository("b/dirty", b"change"), repository("a/clean", b"")],
            Some("the submodule b/dirty has changes not yet committed: save them first"),
        ),
        (
            "a dirty one before a clean one in path order",
            vec![repository("a/dirty", b"change"), repository("b/clean", b"")],
            Some("the submodule a/dirty has changes not yet committed: save them first"),
        ),
        (
            "a dirty nested repository before a dirty submodule in path order",
            vec![repository("zeta", b"z"), repository("nested", b"n")],
            Some("the nested repository nested has changes not yet committed: save them first"),
        ),
    ];
    for (name, entries, expected) in cases {
        assert_eq!(sealed_refusal(&entries, &gitlinks).as_deref(), expected, "{name}");
    }
}
