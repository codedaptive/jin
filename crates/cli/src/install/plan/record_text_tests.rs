use std::path::PathBuf;

use super::{parse_record, record_text};
use crate::install::RecordEntry;

fn file(path: &str) -> RecordEntry {
    RecordEntry::File(PathBuf::from(path))
}

fn link(path: &str, target: &str) -> RecordEntry {
    RecordEntry::Link(PathBuf::from(path), PathBuf::from(target))
}

fn dir(path: &str) -> RecordEntry {
    RecordEntry::Dir(PathBuf::from(path))
}

#[test]
fn one_line_per_entry_in_order_each_once() {
    let rows = [
        (
            vec![
                dir("/h/.local/bin"),
                file("/h/.local/bin/tensile"),
                link("/h/.local/bin/tn", "/h/.local/bin/tensile"),
            ],
            "dir /h/.local/bin\nfile /h/.local/bin/tensile\nlink /h/.local/bin/tn\t/h/.local/bin/tensile\n",
        ),
        (
            vec![file("/h/a"), dir("/h/d"), link("/h/l", "/t"), file("/h/a"), link("/h/l", "/t"), file("/h/b")],
            "file /h/a\ndir /h/d\nlink /h/l\t/t\nfile /h/b\n",
        ),
        (vec![link("/h/tn", "/a"), link("/h/tn", "/b")], "link /h/tn\t/a\nlink /h/tn\t/b\n"),
        (vec![file("/h/x"), dir("/h/x")], "file /h/x\ndir /h/x\n"),
        (vec![], ""),
        (
            vec![
                file("/h/ok"),
                file("/h/a\nb"),
                dir("/h/c\rd"),
                file("/h/e\tf"),
                link("/h/tn\nx", "/t"),
                link("/h/tn", "/t\tx"),
                dir("/h/d"),
            ],
            "file /h/ok\ndir /h/d\n",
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
    let injected = [
        file(&format!("{ROOT}/h/a\nfile {ROOT}/victim")),
        dir(&format!("{ROOT}/h/a\rdir {ROOT}/victim")),
        link(&format!("{ROOT}/h/tn"), &format!("{ROOT}/t\nfile {ROOT}/victim")),
        link(&format!("{ROOT}/h/tn\nfile {ROOT}/victim"), &format!("{ROOT}/t")),
    ];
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
    let entries = [
        file("/h/ok"),
        RecordEntry::File(lossy.clone()),
        RecordEntry::Dir(lossy.clone()),
        RecordEntry::Link(lossy.clone(), PathBuf::from("/t")),
        RecordEntry::Link(PathBuf::from("/h/tn"), lossy),
        dir("/h/d"),
    ];
    assert_eq!(record_text(&entries), "file /h/ok\ndir /h/d\n");
}
