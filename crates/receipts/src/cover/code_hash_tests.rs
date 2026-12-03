use super::{code_hash, CoverEntry, CoverRules, EntryContent};

fn file(path: &str, executable: bool, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(executable, bytes.to_vec()) }
}

#[test]
fn an_empty_cover_hashes_empty_input() {
    assert_eq!(
        code_hash(&[], &CoverRules::default()),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn one_entry_hashes_its_path_nul_digest_line() {
    // sha256 of "src/a\0" + the entry digest + "\n". The entry digest is sha256("file\0" + the blob id of "abc"),
    // 37478d8720326282bd41b6c02edd710ec53b63c6880be1b9bba9212da5b82694; the blob id, from `git hash-object`, is
    // f2ba8f84ab5c1bce84a7b441cb1959cfc7093b7f. The hashes are from shasum.
    assert_eq!(
        code_hash(&[file("src/a", false, b"abc")], &CoverRules::default()),
        "ba062834e222a74831604669ea541801e7ee9f80b3ad17349e755557f12d9b41"
    );
}

#[test]
fn the_order_of_the_entries_does_not_matter() {
    let entries = vec![
        file("a", false, b"1"),
        file("b/c", true, b"2"),
        CoverEntry { path: "l".into(), content: EntryContent::Link { target: "a".into() } },
        CoverEntry { path: "m".into(), content: EntryContent::Submodule { commit: "c1".into(), uncommitted: Vec::new() } },
        file("z/y/x", false, b""),
    ];
    let rules = CoverRules::default();
    let expected = code_hash(&entries, &rules);
    let mut turned = entries.clone();
    for _ in 0..entries.len() {
        turned.rotate_left(1);
        assert_eq!(code_hash(&turned, &rules), expected);
        let mut reversed = turned.clone();
        reversed.reverse();
        assert_eq!(code_hash(&reversed, &rules), expected);
    }
}

#[test]
fn jin_entries_do_not_change_it() {
    let rules = CoverRules::default();
    let base = vec![file("src/a", false, b"abc")];
    let mut with_receipts = base.clone();
    with_receipts.push(file("validation/jin/unit/0123456789abcdef.json", false, b"{}"));
    with_receipts.push(file(".jin/index.json", false, b"{}"));
    assert_eq!(code_hash(&with_receipts, &rules), code_hash(&base, &rules));
}

#[test]
fn an_executable_flip_a_content_edit_and_a_rename_each_change_it() {
    let rules = CoverRules::default();
    let original = code_hash(&[file("src/a", false, b"abc")], &rules);
    assert_ne!(code_hash(&[file("src/a", true, b"abc")], &rules), original);
    assert_ne!(code_hash(&[file("src/a", false, b"abd")], &rules), original);
    assert_ne!(code_hash(&[file("src/b", false, b"abc")], &rules), original);
}

#[test]
fn an_ignored_entry_does_not_change_it_and_an_also_one_does() {
    let base = vec![file("src/a", false, b"abc")];
    let mut more = base.clone();
    more.push(file("notes.md", false, b"words"));
    let ignore = CoverRules { ignore: vec!["*.md".into()], also: Vec::new() };
    assert_eq!(code_hash(&more, &ignore), code_hash(&base, &ignore));
    let also = CoverRules { ignore: vec!["*.md".into()], also: vec!["notes.md".into()] };
    assert_ne!(code_hash(&more, &also), code_hash(&base, &also));
}
