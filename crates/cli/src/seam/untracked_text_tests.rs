use super::untracked_text::untracked_text;
use crate::integration::scratch_repo::Scratch;

#[test]
fn untracked_text_keeps_only_utf8_names() {
    type Row = (&'static str, fn(&Scratch), &'static [&'static str]);
    let rows: &[Row] = &[
        ("literal replacement character", |repo| {
            repo.write("src/plain.rs", "plain");
            repo.write("src/\u{FFFD}.rs", "replacement");
        }, &["src/plain.rs", "src/\u{FFFD}.rs"]),
        // Not on macOS: APFS refuses a file name that is not UTF-8.
        #[cfg(all(unix, not(target_os = "macos")))]
        ("invalid UTF-8", |repo| {
            use std::os::unix::ffi::OsStrExt;
            repo.write("src/plain.rs", "plain");
            std::fs::write(repo.0.join(std::ffi::OsStr::from_bytes(b"src/bad\xff.rs")), b"invalid").unwrap();
        }, &["src/plain.rs"]),
    ];
    for (name, setup, expected) in rows {
        let repo = Scratch::repo();
        setup(&repo);
        assert_eq!(untracked_text(&repo.0).unwrap(), *expected, "{name}");
    }
}
