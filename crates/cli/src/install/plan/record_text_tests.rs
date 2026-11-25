use std::path::PathBuf;

use super::{parse_record, record_text};
use crate::install::RecordEntry;

fn file(path: &str) -> RecordEntry {
    RecordEntry::File(PathBuf::from(path))
}

fn dir(path: &str) -> RecordEntry {
    RecordEntry::Dir(PathBuf::from(path))
}

#[test]
fn one_line_per_entry_in_order_each_once() {
    let rows = [
        (vec![dir("/h/.local/bin"), file("/h/.local/bin/ccjin")], "dir /h/.local/bin\nfile /h/.local/bin/ccjin\n"),
        (vec![file("/h/a"), dir("/h/d"), file("/h/a"), dir("/h/d"), file("/h/b")], "file /h/a\ndir /h/d\nfile /h/b\n"),
        (vec![file("/h/x"), dir("/h/x")], "file /h/x\ndir /h/x\n"),
        (vec![], ""),
        (
            vec![file("/h/ok"), file("/h/a\nb"), dir("/h/c\rd"), file("/h/e\tf"), dir("/h/d")],
            "file /h/ok\nfile /h/e\tf\ndir /h/d\n",
        ),
    ];
    for (entries, want) in rows {
        assert_eq!(record_text(&entries), want, "{entries:?}");
    }
}

// parse_record keeps absolute paths only, and on Windows a path needs a drive to be absolute: every path here,
// the injected ones too, is absolute on the platform, so only the injection guard can keep a line out.
#[cfg(windows)]
const ROOT: &str = "C:";
#[cfg(not(windows))]
const ROOT: &str = "";

#[test]
fn an_injected_line_does_not_come_back_from_parse_record() {
    let injected = [file(&format!("{ROOT}/h/a\nfile {ROOT}/victim")), dir(&format!("{ROOT}/h/a\rdir {ROOT}/victim"))];
    let ok = file(&format!("{ROOT}/h/ok"));
    let d = dir(&format!("{ROOT}/h/d"));
    for entry in injected {
        let entries = [ok.clone(), entry.clone(), d.clone()];
        assert_eq!(parse_record(&record_text(&entries)), vec![ok.clone(), d.clone()], "{entry:?}");
    }
}

#[cfg(unix)]
#[test]
fn an_entry_whose_path_is_not_utf8_is_not_written() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let lossy = PathBuf::from(OsStr::from_bytes(b"/h/\xff"));
    let entries = [file("/h/ok"), RecordEntry::File(lossy.clone()), RecordEntry::Dir(lossy), dir("/h/d")];
    assert_eq!(record_text(&entries), "file /h/ok\ndir /h/d\n");
}
