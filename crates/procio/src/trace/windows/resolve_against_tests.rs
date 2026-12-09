use std::path::PathBuf;

use crate::trace::windows::resolve_against::resolve_against;

#[test]
fn resolve_against_follows_the_windows_rules() {
    let cases: [(&str, Option<&str>, &str, &str); 27] = [
        ("slashes in both", Some("C:/work"), "src/main.rs", r"C:\work\src\main.rs"),
        ("nt prefix", None, r"\??\C:\a\b.txt", r"C:\a\b.txt"),
        ("win32 prefix", None, r"\\?\C:\a", r"C:\a"),
        ("win32 unc prefix", None, r"\\?\UNC\srv\share\f.txt", r"\\srv\share\f.txt"),
        ("nt unc prefix", None, r"\??\UNC\srv\share\x", r"\\srv\share\x"),
        ("prefix on the cwd", Some(r"\\?\C:\work"), "f.txt", r"C:\work\f.txt"),
        ("unc is absolute", Some(r"C:\work"), r"\\srv\share\f", r"\\srv\share\f"),
        ("pipe is absolute", Some(r"C:\work"), r"\\.\pipe\x", r"\\.\pipe\x"),
        ("drive path is absolute", Some(r"C:\work"), r"D:\data\f", r"D:\data\f"),
        ("device path kept", Some(r"C:\work"), r"\Device\HarddiskVolume2\x", r"\Device\HarddiskVolume2\x"),
        ("drive-relative on the cwd's drive", Some(r"C:\work"), "c:rest", r"C:\work\rest"),
        ("drive-relative on another drive", Some(r"C:\work"), "D:rest", r"D:\rest"),
        ("drive-relative with no cwd", None, "D:rest", r"D:\rest"),
        ("rooted under a drive cwd", Some(r"C:\work"), r"\top\f", r"C:\top\f"),
        ("rooted under a unc cwd", Some(r"\\srv\share\dir"), r"\top\f", r"\\srv\share\top\f"),
        ("rooted with no cwd", None, r"\top\f", r"\top\f"),
        ("relative", Some(r"C:\work"), "f.txt", r"C:\work\f.txt"),
        ("relative under a unc cwd", Some(r"\\srv\share"), "f.txt", r"\\srv\share\f.txt"),
        ("relative with no cwd", None, "f.txt", "f.txt"),
        ("dot and dot-dot", None, r"C:\a\.\b\..\c", r"C:\a\c"),
        ("dot-dot never removes the drive root", Some(r"C:\a"), r"..\..\..\x", r"C:\x"),
        ("dot-dot never removes the unc root", None, r"\\srv\share\a\..\..", r"\\srv\share"),
        ("repeated separators", None, r"C:\a\\b\\\c", r"C:\a\b\c"),
        ("trailing separator dropped", Some(r"C:\work\"), "dir\\", r"C:\work\dir"),
        ("drive root keeps its separator", None, r"C:\a\..", r"C:\"),
        ("drive root as named", None, r"\\?\C:\", r"C:\"),
        ("case kept", Some(r"C:\Work"), "File.TXT", r"C:\Work\File.TXT"),
    ];
    for (name, cwd, named, expected) in cases {
        assert_eq!(resolve_against(cwd, named), PathBuf::from(expected), "{name}");
    }
}
