use std::ffi::OsStr;
use std::path::Path;

use super::bin_on_path;

#[test]
fn only_a_whole_folder_of_a_set_path_counts() {
    let bin = Path::new("/h/.local/bin");
    let rows = [
        (Some("/usr/bin:/h/.local/bin"), true),
        (Some("/h/.local/bin/"), true),
        (Some("/usr/bin:/bin"), false),
        (Some("/h/.local/bin/x:/h/.local"), false),
        (Some(""), false),
        (None, false),
    ];
    for (var, want) in rows {
        assert_eq!(bin_on_path(var.map(OsStr::new), bin), want, "{var:?}");
    }
}
