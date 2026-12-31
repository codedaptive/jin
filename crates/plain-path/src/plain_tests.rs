use super::plain;
use std::path::Path;

#[test]
fn gives_each_name_its_plain_form() {
    let rows = [
        ("verbatim drive", r"\\?\C:\a\b", r"C:\a\b"),
        ("object drive", r"\??\c:\a", r"c:\a"),
        ("drive root", r"\\?\C:\", r"C:\"),
        ("final separator and dot kept", r"\\?\C:\a\.\", r"C:\a\.\"),
        (
            "verbatim UNC",
            r"\\?\UNC\server\share\f",
            r"\\server\share\f",
        ),
        ("object UNC", r"\??\UNC\server\share\", r"\\server\share\"),
        ("volume GUID", r"\\?\Volume{0a1b}\a", r"\\?\Volume{0a1b}\a"),
        ("drive with no separator", r"\\?\C:", r"\\?\C:"),
        ("drive with a slash", r"\\?\C:/a", r"\\?\C:/a"),
        ("not a letter", r"\\?\1:\a", r"\\?\1:\a"),
        ("plain UNC", r"\\server\share", r"\\server\share"),
        ("plain drive", r"C:\a", r"C:\a"),
        ("dots and separators", "/a/./b/../", "/a/./b/../"),
        ("prefix alone", r"\\?\", r"\\?\"),
        ("empty", "", ""),
    ];
    for (row, named, wanted) in rows {
        assert_eq!(plain(Path::new(named)).as_os_str(), wanted, "{row}");
    }
}

#[cfg(unix)]
#[test]
fn keeps_bytes_that_are_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let named = Path::new(OsStr::from_bytes(b"\\\\?\\C:\\a\xff"));
    assert_eq!(plain(named).as_os_str().as_bytes(), b"C:\\a\xff");
}

#[cfg(windows)]
#[test]
fn keeps_units_that_are_not_utf16() {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    let mut named: Vec<u16> = r"\\?\C:\a".encode_utf16().collect();
    named.push(0xd800);
    let found = plain(Path::new(&OsString::from_wide(&named)));
    assert_eq!(
        found.as_os_str().encode_wide().collect::<Vec<_>>(),
        named[4..]
    );
}
