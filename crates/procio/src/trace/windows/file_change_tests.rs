use super::file_change::FileChange;

#[test]
fn file_change_records_only_successful_deletes_and_renames() {
    let mut rename = vec![0; std::mem::size_of::<usize>()];
    rename.extend(42usize.to_ne_bytes());
    rename.extend(4u32.to_ne_bytes());
    rename.extend([b'a', 0, 0xa9, 0x03, b'x', 0]);
    let renamed = || Some(FileChange::Rename { root: std::ptr::without_provenance_mut(42), name: "aΩ".into() });
    for (label, status, class, data, expected) in [
        ("delete", 0, 13, &[1][..], Some(FileChange::Remove)),
        ("clear delete", 0, 13, &[0][..], None),
        ("delete with other flags", 0, 64, &[3, 0, 0, 0][..], Some(FileChange::Remove)),
        ("other flags only", 0, 64, &[2, 0, 0, 0][..], None),
        ("failed delete", -1, 13, &[1][..], None),
        ("rename", 0, 10, rename.as_slice(), renamed()),
        ("rename ex", 0, 65, rename.as_slice(), renamed()),
        ("failed rename", -1, 65, rename.as_slice(), None),
        ("pending rename", 0x103, 10, rename.as_slice(), None),
    ] {
        assert!(FileChange::tracks(class), "{label}");
        let actual = unsafe { FileChange::decode(status, class, data.as_ptr().cast(), data.len().try_into().unwrap()) };
        assert_eq!(actual, expected, "{label}");
    }
}
