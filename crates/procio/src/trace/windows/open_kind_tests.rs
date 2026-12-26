use crate::trace::windows::open_kind::open_kind;

#[test]
fn open_kind_names_what_the_open_did() {
    let cases: [(&str, bool, bool, bool, u32, bool, &str); 14] = [
        ("created", true, true, true, 0x4000_0000, false, "create"),
        ("created folder", true, true, true, 0x0010_0001, true, "create"),
        ("GENERIC_WRITE", true, false, false, 0x4000_0000, false, "write"),
        ("FILE_WRITE_DATA", true, false, false, 0x0000_0002, false, "write"),
        ("FILE_APPEND_DATA", true, false, false, 0x0000_0004, false, "write"),
        ("create_dir on an existing folder", false, false, true, 0x0010_0001, true, "probe"),
        ("failed CREATE_NEW for writing", false, true, true, 0x4000_0000, false, "probe"),
        ("FILE_READ_ATTRIBUTES and SYNCHRONIZE", true, false, false, 0x0010_0080, false, "probe"),
        ("attributes of a folder", true, false, false, 0x0010_0080, true, "probe"),
        ("FILE_LIST_DIRECTORY on a folder", true, false, false, 0x0010_0001, true, "list"),
        ("FILE_READ_DATA on a file", true, false, false, 0x0010_0001, false, "path"),
        ("GENERIC_READ on a folder", true, false, false, 0x8000_0000, true, "list"),
        ("GENERIC_READ on a file", true, false, false, 0x8000_0000, false, "path"),
        ("failed FILE_READ_DATA", false, false, false, 0x0000_0001, false, "path"),
    ];
    let failed: Vec<String> = cases
        .into_iter()
        .filter_map(|(label, success, created, exclusive, access, folder, expected)| {
            let kind = open_kind(success, created, exclusive, access, folder);
            (kind != expected).then(|| format!("{label}: expected {expected}, got {kind}"))
        })
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
}
