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
        named: Default::default(),
        children: children.iter().map(|(pid, image)| (*pid, PathBuf::from(image))).collect(),
        unseen: unseen.iter().map(|(pid, image)| (*pid, PathBuf::from(image))).collect(),
    }
}

#[test]
fn parse_report_reads_each_line_kind() {
    let cases = [
        (
            "named reads grouped by thread without adding reads",
            "cwd\tC:\\w\npath\tsrc\\a.rs\nnamed\tcase_one\tsrc\\a.rs\nnamed\tcase_two\tC:\\w\\b.rs\nnamed\tcase_one\tC:\\w\\c.rs\n",
            ProcessReport {
                named: [
                    ("case_one".into(), [PathBuf::from(r"C:\w\src\a.rs"), PathBuf::from(r"C:\w\c.rs")].into_iter().collect()),
                    ("case_two".into(), [PathBuf::from(r"C:\w\b.rs")].into_iter().collect()),
                ].into_iter().collect(),
                ..report(None, &[(r"C:\w\src\a.rs", Open)], &[], &[])
            },
        ),
        ("named missing a path is skipped", "cwd\tC:\\w\nnamed\tcase_one\n", report(None, &[], &[], &[])),
        ("named device is skipped", "cwd\tC:\\w\nnamed\tcase_one\tNUL.txt\n", report(None, &[], &[], &[])),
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
        ("a relative nul adds no read", "cwd\tC:\\work\npath\tnul\n", report(None, &[], &[], &[])),
        ("a device with an extension adds no read", "path\tC:\\work\\NUL.txt\n", report(None, &[], &[], &[])),
        ("a near miss is still read", "cwd\tC:\\work\npath\tnul1\n", report(None, &[(r"C:\work\nul1", Open)], &[], &[])),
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
    let mut failures = Vec::new();
    for (name, text, expected) in cases {
        let actual = parse_report(text);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    for (path, expected_read) in [
        ("nul", None),
        ("NUL", None),
        ("Nul", None),
        ("con", None),
        ("prn", None),
        ("aux", None),
        ("com1", None),
        ("com9", None),
        ("lpt1", None),
        ("lpt9", None),
        ("nul.txt", None),
        ("NUL.log", None),
        (r"C:\work\nul", None),
        (r"\\.\nul", None),
        (r"\\?\C:\x\nul", None),
        (r"\??\NUL", None),
        ("C:/work/nul", None),
        ("nul.", None),
        ("nul ", None),
        ("COM¹", None),
        ("com²", None),
        ("LPT³", None),
        ("CONIN$", None),
        ("conout$", None),
        (r"C:\work\CONIN$", None),
        ("CONIN$.txt", None),
        ("CONIN", Some("CONIN")),
        ("CONOUT$X", Some("CONOUT$X")),
        ("nul1", Some("nul1")),
        ("con_x", Some("con_x")),
        ("COM0", Some("COM0")),
        ("COM10", Some("COM10")),
        ("LPT0", Some("LPT0")),
        ("null", Some("null")),
        ("cnul", Some("cnul")),
        ("nulx", Some("nulx")),
        (r"C:\nul\file.txt", Some(r"C:\nul\file.txt")),
        ("", Some("")),
        ("C:\\work\\", Some(r"C:\work")),
        (r"C:\work\src\main.rs", Some(r"C:\work\src\main.rs")),
    ] {
        let read = expected_read.map(|path| (path, Open));
        let expected = report(None, read.as_slice(), &[], &[]);
        let actual = parse_report(&format!("path\t{path}\n"));
        if actual != expected {
            failures.push(format!("{path:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
