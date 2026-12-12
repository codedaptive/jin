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

fn dir(path: &str) -> RecordEntry {
    RecordEntry::Dir(PathBuf::from(rooted(path)))
}

#[test]
fn each_line_form_reads_back_and_other_lines_are_skipped() {
    let rows = [
        ("file /home/.cursor/skills/ccjin/SKILL.md\n", vec![file("/home/.cursor/skills/ccjin/SKILL.md")]),
        (
            "dir /h/.local/bin\nfile /h/.local/bin/ccjin\n",
            vec![dir("/h/.local/bin"), file("/h/.local/bin/ccjin")],
        ),
        ("file /h/My Files/SKILL.md\n", vec![file("/h/My Files/SKILL.md")]),
        ("file /h/a\tb\n", vec![file("/h/a\tb")]),
        ("link /h/.local/bin/x\t/h/.local/bin/ccjin\nfile /h/ok\n", vec![file("/h/ok")]),
        ("\nlnk /h/x\nfile\nfile \nfile relative/x\ndir ../up\nFILE /h/a\nfile /h/b\n", vec![file("/h/b")]),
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
        vec![dir("/h/.local/state/ccjin"), file("/h/.local/state/ccjin/installed")],
        vec![file("/x y/z"), dir("/x y"), file("/q")],
    ];
    for entries in cases {
        assert_eq!(parse_record(&record_text(&entries)), entries);
    }
}
