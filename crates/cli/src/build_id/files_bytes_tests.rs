use std::path::PathBuf;

use super::files_bytes;
use crate::integration::scratch_repo::Scratch;

#[test]
fn files_bytes_writes_each_path_and_contents_in_path_order() {
    let folder = Scratch::new();
    folder.write("a.rs", "A");
    folder.write("b/c.rs", "C");
    let rows: [(&str, Vec<&str>, &[u8]); 2] = [
        ("two files given out of order", vec!["b/c.rs", "a.rs"], b"a.rs\0A\0b/c.rs\0C\0"),
        ("a path that does not exist", vec!["gone.rs"], b"gone.rs\0\0"),
    ];
    for (name, paths, expected) in rows {
        let bytes = files_bytes(&folder.0, paths.into_iter().map(PathBuf::from).collect());
        assert_eq!(bytes, expected, "{name}");
    }
}
