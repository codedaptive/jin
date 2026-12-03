use super::EntryContent;

/// A row: what it shows, the entry built, the entry expected.
type Row = (&'static str, EntryContent, EntryContent);

#[test]
fn file_builds_a_file_entry_with_its_bit_and_bytes_and_no_id() {
    let rows: [Row; 2] = [
        (
            "plain",
            EntryContent::file(false, b"abc".to_vec()),
            EntryContent::File { executable: false, bytes: b"abc".to_vec(), id: None },
        ),
        (
            "executable",
            EntryContent::file(true, b"abc".to_vec()),
            EntryContent::File { executable: true, bytes: b"abc".to_vec(), id: None },
        ),
    ];
    for (name, built, expected) in rows {
        assert_eq!(built, expected, "{name}");
    }
}
