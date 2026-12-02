use super::{CoverEntry, EntryContent};

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: bytes.to_vec() } }
}

#[test]
fn an_entry_holds_its_path_and_content() {
    let entry = file("src/a.rs", b"fn a() {}");
    assert_eq!(entry.path, "src/a.rs");
    assert_eq!(entry.content, EntryContent::File { executable: false, bytes: b"fn a() {}".to_vec() });
}

#[test]
fn entries_are_equal_only_when_path_and_content_both_are() {
    assert_eq!(file("src/a.rs", b"x"), file("src/a.rs", b"x"));
    assert_ne!(file("src/a.rs", b"x"), file("src/b.rs", b"x"));
    assert_ne!(file("src/a.rs", b"x"), file("src/a.rs", b"y"));
}

#[test]
fn a_clone_is_independent_of_the_original() {
    let original = file("src/a.rs", b"x");
    let mut copy = original.clone();
    copy.path.push('x');
    assert_eq!(original.path, "src/a.rs");
    assert_eq!(copy.path, "src/a.rsx");
}
