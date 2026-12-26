use std::path::PathBuf;

use crate::trace::windows::parse_report::parse_report;
use crate::trace::windows::process_report::ProcessReport;
use crate::ReadKind::{self, Create, List, Open, Probe, Write};

fn report(
    image: Option<&str>,
    read: &[(&str, ReadKind)],
    children: &[(u32, &str)],
    unseen: &[(u32, &str)],
) -> ProcessReport {
    ProcessReport {
        image: image.map(PathBuf::from),
        read: read.iter().map(|(path, kind)| (PathBuf::from(path), *kind)).collect(),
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
                &[(r"C:\work\src\main.rs", Open)],
                &[(42, r"C:\tools\b.exe")],
                &[(43, r"C:\tools\c32.exe")],
            ),
        ),
        (
            "cwd changes between paths",
            "cwd\tC:\\one\npath\ta.txt\ncwd\tD:\\two\npath\tb.txt\npath\t\\\\?\\C:\\abs.txt\n",
            report(None, &[(r"C:\one\a.txt", Open), (r"D:\two\b.txt", Open), (r"C:\abs.txt", Open)], &[], &[]),
        ),
        ("path before any cwd", "path\trel.txt\n", report(None, &[("rel.txt", Open)], &[], &[])),
        ("a listed folder", "cwd\tC:\\work\nlist\tsrc\n", report(None, &[(r"C:\work\src", List)], &[], &[])),
        ("a probed path", "cwd\tC:\\work\nprobe\ta.txt\n", report(None, &[(r"C:\work\a.txt", Probe)], &[], &[])),
        ("a created path", "create\tC:\\new.txt\n", report(None, &[(r"C:\new.txt", Create)], &[], &[])),
        ("probed then opened", "probe\tC:\\a\npath\tC:\\a\n", report(None, &[(r"C:\a", Open)], &[], &[])),
        ("opened then probed", "path\tC:\\a\nprobe\tC:\\a\n", report(None, &[(r"C:\a", Open)], &[], &[])),
        ("opened then written", "path\tC:\\a\nwrite\tC:\\a\n", report(None, &[(r"C:\a", Write)], &[], &[])),
        (
            "unknown kind and too few fields skipped",
            "open\tC:\\x\nchild\t42\nunseen\nimage\tC:\\a.exe\n",
            report(Some(r"C:\a.exe"), &[], &[], &[]),
        ),
        ("bad pid skipped", "child\tabc\tC:\\b.exe\nunseen\t-1\tC:\\c.exe\n", report(None, &[], &[], &[])),
        (
            "cut-off last line skipped",
            "image\tC:\\a.exe\npath\tC:\\whole.txt\npath\tC:\\cu",
            report(Some(r"C:\a.exe"), &[(r"C:\whole.txt", Open)], &[], &[]),
        ),
        ("only a cut-off line", "image\tC:\\a.e", report(None, &[], &[], &[])),
        ("empty", "", report(None, &[], &[], &[])),
    ];
    for (name, text, expected) in cases {
        assert_eq!(parse_report(text), expected, "{name}");
    }
}
