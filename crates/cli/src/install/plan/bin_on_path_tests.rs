use std::ffi::OsString;
use std::path::Path;

use super::bin_on_path;

#[test]
fn only_a_whole_folder_of_a_set_path_counts() {
    let bin = Path::new("/h/.local/bin");
    // Each row's folders, joined with the platform's PATH separator.
    let rows: [(Option<&[&str]>, bool); 6] = [
        (Some(&["/usr/bin", "/h/.local/bin"]), true),
        (Some(&["/h/.local/bin/"]), true),
        (Some(&["/usr/bin", "/bin"]), false),
        (Some(&["/h/.local/bin/x", "/h/.local"]), false),
        (Some(&[""]), false),
        (None, false),
    ];
    for (dirs, want) in rows {
        let var: Option<OsString> = dirs.map(|dirs| std::env::join_paths(dirs).unwrap());
        assert_eq!(bin_on_path(var.as_deref(), bin), want, "{var:?}");
    }
}
