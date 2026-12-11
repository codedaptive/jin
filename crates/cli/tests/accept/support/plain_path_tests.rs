use std::path::PathBuf;

use super::plain_path;

#[test]
fn plain_path_drops_the_verbatim_prefix_only_where_a_plain_form_exists() {
    let rows = [
        ("verbatim UNC", r"\\?\UNC\srv\share\a", r"\\srv\share\a"),
        ("verbatim drive", r"\\?\C:\a\b", r"C:\a\b"),
        ("verbatim lower-case drive", r"\\?\d:\x", r"d:\x"),
        ("plain drive", r"C:\a", r"C:\a"),
        ("unix path", "/private/var/x", "/private/var/x"),
        ("verbatim volume", r"\\?\Volume{1234-abcd}\x", r"\\?\Volume{1234-abcd}\x"),
        ("verbatim with no drive", r"\\?\C", r"\\?\C"),
    ];
    for (row, input, expected) in rows {
        assert_eq!(plain_path(PathBuf::from(input)), PathBuf::from(expected), "row {row}");
    }
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let not_utf8 = PathBuf::from(OsStr::from_bytes(b"\\\\?\\C:\\\xff"));
        assert_eq!(plain_path(not_utf8.clone()), not_utf8, "row not UTF-8");
    }
}
