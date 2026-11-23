use crate::member_folders::member_folders;
use crate::test_reader::TestReader;
use crate::EntryKind;

fn file(path: &str) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, b"[package]\nname = \"x\"\n".to_vec())
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

/// A case: its name, the members, the exclude entries, and the folders found or the whole error with whether it is a
/// read failure.
type Row = (&'static str, &'static [&'static str], &'static [&'static str], Result<&'static [&'static str], (&'static str, bool)>);

#[test]
fn member_folders_resolves_members_and_globs_minus_exclude() {
    let reader = TestReader {
        entries: vec![
            file("Cargo.toml"),
            file("crates/a/Cargo.toml"),
            file("crates/a/src/lib.rs"),
            file("crates/ab/Cargo.toml"),
            file("crates/b/Cargo.toml"),
            file("crates/docs/README.md"),
            file("crates/c.rs"),
            file("tools/x/Cargo.toml"),
        ],
        refused: vec![],
    };
    let rows: [Row; 12] = [
        ("a glob drops a folder without Cargo.toml and files", &["crates/*"], &[], Ok(&["crates/a", "crates/ab", "crates/b"])),
        ("a plain member", &["tools/x"], &[], Ok(&["tools/x"])),
        ("a plain member is kept without Cargo.toml", &["tools/missing"], &[], Ok(&["tools/missing"])),
        ("leading ./ and trailing / removed", &["./tools/x/"], &[], Ok(&["tools/x"])),
        ("the top", &["."], &[], Ok(&["."])),
        ("a partial glob", &["crates/a*"], &[], Ok(&["crates/a", "crates/ab"])),
        ("? is one character", &["crates/?"], &[], Ok(&["crates/a", "crates/b"])),
        ("exclude one member, not its prefix siblings", &["crates/*"], &["crates/a"], Ok(&["crates/ab", "crates/b"])),
        ("exclude a parent folder, normalised", &["crates/*", "tools/x"], &["./crates/"], Ok(&["tools/x"])),
        ("sorted, and a glob and a plain member give one entry", &["tools/x", "crates/*", "crates/a"], &[], Ok(&["crates/a", "crates/ab", "crates/b", "tools/x"])),
        (
            "a member outside the repository",
            &["crates/*", "../other"],
            &[],
            Err(("the workspace member `../other` is outside the repository: fix the members list, or write tensile.toml by hand", false)),
        ),
        ("no members", &[], &[], Ok(&[])),
    ];
    let mut failures = Vec::new();
    for (name, members, exclude, expected) in rows {
        let got = member_folders(&reader, &strings(members), &strings(exclude)).map_err(|e| (e.to_string(), e.is_read_failure()));
        let want = expected.map(strings).map_err(|(message, read)| (message.to_owned(), read));
        if got != want {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
