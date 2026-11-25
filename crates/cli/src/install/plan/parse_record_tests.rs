use std::path::PathBuf;

use super::{parse_record, record_text};
use crate::install::RecordEntry;

// parse_record keeps absolute paths only, and on Windows a path needs a drive to be absolute.
#[cfg(windows)]
const ROOT: &str = "C:";
#[cfg(not(windows))]
const ROOT: &str = "";

/// `text` with ROOT put before each `/` that starts it or follows a space, tab or line break: the unix-form
/// literals below as the platform's absolute paths.
fn rooted(text: &str) -> String {
    let mut out = String::new();
    let mut before = '\n';
    for c in text.chars() {
        if c == '/' && matches!(before, ' ' | '\t' | '\n' | '\r') {
            out.push_str(ROOT);
        }
        out.push(c);
        before = c;
    }
    out
}

fn file(path: &str) -> RecordEntry {
    RecordEntry::File(PathBuf::from(rooted(path)))
}

fn link(path: &str, target: &str) -> RecordEntry {
    RecordEntry::Link(PathBuf::from(rooted(path)), PathBuf::from(rooted(target)))
}

fn dir(path: &str) -> RecordEntry {
    RecordEntry::Dir(PathBuf::from(rooted(path)))
}

#[test]
fn each_line_form_reads_back_and_other_lines_are_skipped() {
    let rows = [
        (
            "dir /h/.local/bin\nfile /h/.local/bin/tensile\nlink /h/.local/bin/tn\t/h/.local/bin/tensile\n",
            vec![
                dir("/h/.local/bin"),
                file("/h/.local/bin/tensile"),
                link("/h/.local/bin/tn", "/h/.local/bin/tensile"),
            ],
        ),
        ("file /h/My Files/SKILL.md\n", vec![file("/h/My Files/SKILL.md")]),
        ("link /h/my bin/tn\t/opt/my apps/tensile\n", vec![link("/h/my bin/tn", "/opt/my apps/tensile")]),
        ("link /h/tn\t/t/a\tb\n", vec![link("/h/tn", "/t/a\tb")]),
        ("\nlnk /h/tn\nfile\nfile \nfile relative/x\ndir ../up\nFILE /h/a\nfile /h/b\n", vec![file("/h/b")]),
        (
            "link /h/tn /h/tensile\nlink /h/tn\nlink tn\t/h/tensile\nlink /h/tn\ttensile\nlink /h/tn\t\n\
             link /h/ok\t/t\n",
            vec![link("/h/ok", "/t")],
        ),
        ("file /h/a\nfile /h/a\ndir /h/d\nfile /h/a\n", vec![file("/h/a"), dir("/h/d")]),
        ("dir /h/d", vec![dir("/h/d")]),
    ];
    for (text, want) in rows {
        assert_eq!(parse_record(&rooted(text)), want, "{text:?}");
    }
}

#[test]
fn record_text_reads_back_unchanged() {
    let cases = [
        vec![],
        vec![file("/a")],
        vec![dir("/h/.local/state/tensile"), file("/h/.local/state/tensile/installed")],
        vec![file("/x y/z"), dir("/x y"), link("/x y/tn", "/q r/tensile"), file("/q")],
    ];
    for entries in cases {
        assert_eq!(parse_record(&record_text(&entries)), entries);
    }
}
