use std::path::{Path, PathBuf};

use super::legacy_check_folder;

#[test]
fn legacy_check_folder_is_the_raw_id_beside_the_folder_when_it_is_one_plain_name() {
    let rows: [(&str, &str, Option<&str>); 5] = [
        ("/r/unit", "unit", None),
        ("/r/unit-0123456789abcdef", "Unit", Some("/r/Unit")),
        ("/r/cargo-test-0031fd18feb55b6b", "cargo test", Some("/r/cargo test")),
        ("/r/a-b-0123456789abcdef", "a/b", None),
        ("/r/check-0123456789abcdef", "..", None),
    ];
    for (folder, id, want) in rows {
        assert_eq!(legacy_check_folder(Path::new(folder), id), want.map(PathBuf::from), "{id:?}");
    }
}
