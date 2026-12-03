use super::EntryContent;

#[test]
fn file_with_id_builds_a_file_entry_with_its_bit_bytes_and_id() {
    let id = "f2ba8f84ab5c1bce84a7b441cb1959cfc7093b7f";
    assert_eq!(
        EntryContent::file_with_id(true, b"abc".to_vec(), id.into()),
        EntryContent::File { executable: true, bytes: b"abc".to_vec(), id: Some(id.into()) },
    );
}
