use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::trace::windows::parse_report::parse_report;
use crate::trace::windows::process_report::ProcessReport;

fn report(image: Option<&str>, read: &[&str], children: &[(u32, &str)], unseen: &[(u32, &str)]) -> ProcessReport {
    ProcessReport {
        image: image.map(PathBuf::from),
        writes: Default::default(),
        read: read.iter().map(PathBuf::from).collect::<BTreeSet<_>>(),
        children: children.iter().map(|(pid, image)| (*pid, PathBuf::from(image))).collect(),
        unseen: unseen.iter().map(|(pid, image)| (*pid, PathBuf::from(image))).collect(),
    }
}

#[test]
fn parse_report_reads_each_line_kind() {
    let cases = [
        (
            "every kind",
            "image\tC:\\tools\\a.exe\ncwd\tC:\\work\npath\tsrc\\main.rs\nchild\t42\tC:\\tools\\b.exe\n\
             unseen\t43\tC:\\tools\\c32.exe\n",
            report(
                Some(r"C:\tools\a.exe"),
                &[r"C:\work\src\main.rs"],
                &[(42, r"C:\tools\b.exe")],
                &[(43, r"C:\tools\c32.exe")],
            ),
        ),
        (
            "cwd changes between paths",
            "cwd\tC:\\one\npath\ta.txt\ncwd\tD:\\two\npath\tb.txt\npath\t\\\\?\\C:\\abs.txt\n",
            report(None, &[r"C:\one\a.txt", r"D:\two\b.txt", r"C:\abs.txt"], &[], &[]),
        ),
        ("path before any cwd", "path\trel.txt\n", report(None, &["rel.txt"], &[], &[])),
        (
            "unknown kind and too few fields skipped",
            "open\tC:\\x\nchild\t42\nunseen\nimage\tC:\\a.exe\n",
            report(Some(r"C:\a.exe"), &[], &[], &[]),
        ),
        ("bad pid skipped", "child\tabc\tC:\\b.exe\nunseen\t-1\tC:\\c.exe\n", report(None, &[], &[], &[])),
        (
            "cut-off last line skipped",
            "image\tC:\\a.exe\npath\tC:\\whole.txt\npath\tC:\\cu",
            report(Some(r"C:\a.exe"), &[r"C:\whole.txt"], &[], &[]),
        ),
        ("only a cut-off line", "image\tC:\\a.e", report(None, &[], &[], &[])),
        ("empty", "", report(None, &[], &[], &[])),
    ];
    for (name, text, expected) in cases {
        assert_eq!(parse_report(text), expected, "{name}");
    }
}
