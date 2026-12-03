use super::EntryContent;

#[test]
fn the_executable_bit_alone_makes_two_files_differ() {
    let plain = EntryContent::File { executable: false, bytes: b"x".to_vec() };
    let exec = EntryContent::File { executable: true, bytes: b"x".to_vec() };
    assert_ne!(plain, exec);
    assert_eq!(plain, EntryContent::File { executable: false, bytes: b"x".to_vec() });
}

#[test]
fn kinds_differ_even_when_they_hold_the_same_text() {
    let file = EntryContent::File { executable: false, bytes: b"target".to_vec() };
    let link = EntryContent::Link { target: "target".into() };
    let sub = EntryContent::Submodule { commit: "target".into(), uncommitted: Vec::new() };
    assert_ne!(file, link);
    assert_ne!(link, sub);
    assert_ne!(file, sub);
}

#[test]
fn a_submodule_with_uncommitted_changes_differs_from_the_clean_one() {
    let clean = EntryContent::Submodule { commit: "ab12".into(), uncommitted: Vec::new() };
    let edited = EntryContent::Submodule { commit: "ab12".into(), uncommitted: b"diff".to_vec() };
    assert_ne!(clean, edited);
}

#[test]
fn a_clone_is_independent_of_the_original() {
    let original = EntryContent::Link { target: "a".into() };
    let mut copy = original.clone();
    if let EntryContent::Link { target } = &mut copy {
        target.push('b');
    }
    assert_eq!(original, EntryContent::Link { target: "a".into() });
    assert_eq!(copy, EntryContent::Link { target: "ab".into() });
}

#[test]
fn file_builds_a_file_entry_with_its_executable_bit_and_bytes() {
    let rows = [
        (EntryContent::file(false, b"abc".to_vec()), EntryContent::File { executable: false, bytes: b"abc".to_vec() }),
        (EntryContent::file(true, b"abc".to_vec()), EntryContent::File { executable: true, bytes: b"abc".to_vec() }),
    ];
    for (built, expected) in rows {
        assert_eq!(built, expected);
    }
}
