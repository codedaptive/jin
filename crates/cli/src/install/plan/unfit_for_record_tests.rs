use std::path::Path;

use super::unfit_for_record::unfit_for_record;

#[test]
fn a_line_break_is_unfit_and_other_text_is_fit() {
    let rows = [
        ("/h/a\nfile /victim", true),
        ("/h/a\r", true),
        ("\t/h/a", false),
        ("/h/.local/bin/ccjin", false),
        ("/h/my bin/cc\u{1}ji\u{b}n", false),
        ("/h/caf\u{e9}/ccjin", false),
    ];
    for (path, want) in rows {
        assert_eq!(unfit_for_record(Path::new(path)), want, "{path:?}");
    }
}

#[cfg(unix)]
#[test]
fn a_path_that_is_not_utf8_is_unfit() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    assert!(unfit_for_record(Path::new(OsStr::from_bytes(b"/h/\xff"))));
}
