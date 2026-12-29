use std::ffi::OsStr;

use crate::trace::windows::resolve_against::resolve_against;

#[test]
fn resolve_against_follows_the_windows_rules() {
    let cases = [
        ("slashes in both", Some("C:/work/"), "src/main.rs", "C:/work/src/main.rs"),
        ("root from slash cwd", Some("C:/work"), "/foo", "C:/foo"),
        ("drive path with slash", Some(r"D:\work"), "C:/work/file", "C:/work/file"),
        ("forward slashes kept", None, "C:/work/file", "C:/work/file"),
        (
            "nt volume GUID ignores cwd",
            Some(r"D:\work"),
            r"\??\Volume{01234567-89ab-cdef-0123-456789abcdef}\file",
            r"\??\Volume{01234567-89ab-cdef-0123-456789abcdef}\file",
        ),
        (
            "win32 volume GUID kept",
            None,
            r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\file",
            r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\file",
        ),
        ("nt prefix", None, r"\??\C:\a\b.txt", r"C:\a\b.txt"),
        ("win32 prefix", None, r"\\?\C:\a", r"C:\a"),
        ("win32 unc prefix", None, r"\\?\UNC\srv\share\f.txt", r"\\srv\share\f.txt"),
        ("nt unc prefix", None, r"\??\UNC\srv\share\x", r"\\srv\share\x"),
        ("prefix on the cwd", Some(r"\\?\C:\work"), "f.txt", r"C:\work\f.txt"),
        ("unc is absolute", Some(r"C:\work"), r"\\srv\share\f", r"\\srv\share\f"),
        ("pipe is absolute", Some(r"C:\work"), r"\\.\pipe\x", r"\\.\pipe\x"),
        ("drive path is absolute", Some(r"C:\work"), r"D:\data\f", r"D:\data\f"),
        ("device path kept", Some(r"C:\work"), r"\Device\HarddiskVolume2\x", r"\Device\HarddiskVolume2\x"),
        ("mixed-case device path kept", Some(r"C:\work"), r"\dEvIcE\HarddiskVolume2\x", r"\dEvIcE\HarddiskVolume2\x"),
        ("bare device with cwd", Some(r"C:\work"), r"\Device\", r"\Device\"),
        ("bare device without cwd", None, r"\Device\", r"\Device\"),
        ("device without trailing separator with cwd", Some(r"C:\work"), r"\Device", r"C:\Device"),
        ("device without trailing separator without cwd", None, r"\Device", ""),
        ("relative under native device cwd", Some(r"\Device\HarddiskVolume2\work"), "file.txt", r"\Device\HarddiskVolume2\work\file.txt"),
        ("drive-relative on the cwd's drive", Some(r"C:\work"), "c:rest", r"C:\work\rest"),
        ("rooted under a drive cwd", Some(r"C:\work"), r"\top\f", r"C:\top\f"),
        ("rooted under a unc cwd", Some(r"\\srv\share\dir"), r"\top\f", r"\\srv\share\top\f"),
        ("relative", Some(r"C:\work"), "f.txt", r"C:\work\f.txt"),
        ("relative under a unc cwd", Some(r"\\srv\share"), "f.txt", r"\\srv\share\f.txt"),
        ("dot and dot-dot kept for resolution", None, r"C:\a\.\b\..\c", r"C:\a\.\b\..\c"),
        ("parent steps under drive", Some(r"C:\a"), r"..\..\..\x", r"C:\a\..\..\..\x"),
        ("parent steps under unc", None, r"\\srv\share\a\..\..", r"\\srv\share\a\..\.."),
        ("missing parent kept", Some(r"C:\work"), r"missing\..\file", r"C:\work\missing\..\file"),
        ("repeated separators kept", None, r"C:\a\\b\\\c", r"C:\a\\b\\\c"),
        ("trailing separator kept for resolution", Some(r"C:\work\"), r"dir\", r"C:\work\dir\"),
        ("final parent kept for resolution", None, r"C:\a\..", r"C:\a\.."),
        ("drive root as named", None, r"\\?\C:\", r"C:\"),
        ("case kept", Some(r"C:\Work"), "File.TXT", r"C:\Work\File.TXT"),
    ];
    let mut failed = Vec::new();
    for (name, cwd, named, expected) in cases {
        let actual = resolve_against(cwd, named);
        if actual.as_os_str() != OsStr::new(expected) {
            failed.push((name, actual, expected));
        }
    }
    assert!(failed.is_empty(), "failed rows (name, actual, expected): {failed:#?}");
}
