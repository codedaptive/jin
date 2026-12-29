use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use plain_path::key_or_named as key;

use crate::trace::windows::parse_report::parse_report;
use crate::trace::windows::process_report::ProcessReport;
use crate::ReadKind::{self, Create, List, Open, Probe, Write};
use crate::UnseenWhy::{ReadLost, UnknownBase};

fn report(
    image: Option<&str>,
    read: &[(&str, ReadKind)],
    children: &[(u32, &str)],
    unseen: &[(u32, &str)],
) -> ProcessReport {
    ProcessReport {
        image: image.map(PathBuf::from),
        read_loss: None,
        unresolved: Default::default(),
        removed: Default::default(),
        renamed: Default::default(),
        unresolved_removed: Default::default(),
        unresolved_rename_from: Default::default(),
        unresolved_rename_to: Default::default(),
        read: read.iter().map(|(path, kind)| (PathBuf::from(path), *kind)).collect(),
        named: Default::default(),
        children: children.iter().map(|(pid, image)| (*pid, PathBuf::from(image))).collect(),
        unseen: unseen.iter().map(|(pid, image)| (*pid, PathBuf::from(image))).collect(),
    }
}

#[cfg(not(windows))]
fn key(path: &Path, _: fn(&std::io::Error) -> bool) -> (PathBuf, bool) {
    (path.to_path_buf(), path.to_string_lossy().contains(r"\nul\"))
}

#[test]
fn parse_report_keeps_keyed_removes_and_renames_out_of_reads() {
    let cases = [
        ("remove", "remove\tC:\\alias\\gone\n", vec![r"D:\real\gone"], vec![],
            vec![r"D:\real\gone"], vec![], vec![]),
        ("rename", "rename\tC:\\alias\\before\tC:\\alias\\after\n", vec![],
            vec![(r"D:\real\after", r"D:\real\before")], vec![], vec![r"D:\real\before"], vec![r"D:\real\after"]),
        ("relative", "cwd\tC:\\alias\nremove\tgone\nrename\tbefore\tafter\n",
            vec![r"D:\real\gone"], vec![(r"D:\real\after", r"D:\real\before")],
            vec![r"D:\real\gone"], vec![r"D:\real\before"], vec![r"D:\real\after"]),
        ("source only", "rename\tC:\\alias\\before\tC:\\alias\\resolved_after\n", vec![],
            vec![(r"D:\real\resolved_after", r"D:\real\before")], vec![], vec![r"D:\real\before"], vec![]),
        ("destination only", "rename\tC:\\alias\\resolved_before\tC:\\alias\\after\n", vec![],
            vec![(r"D:\real\after", r"D:\real\resolved_before")], vec![], vec![], vec![r"D:\real\after"]),
        ("resolved remove", "remove\tC:\\alias\\resolved_gone\n", vec![r"D:\real\resolved_gone"], vec![],
            vec![], vec![], vec![]),
    ];
    for (label, text, removed, renamed, unresolved_removed, unresolved_from, unresolved_to) in cases {
        let actual = parse_report(text, |path, _| {
            (path.to_string_lossy().replace(r"C:\alias", r"D:\real").into(), !path.to_string_lossy().contains("resolved_"))
        });
        assert_eq!(actual.removed, removed.into_iter().map(PathBuf::from).collect(), "{label}");
        assert_eq!(actual.renamed, renamed.into_iter().map(|(to, from)| (to.into(), from.into())).collect(), "{label}");
        assert_eq!(actual.unresolved_removed, unresolved_removed.into_iter().map(PathBuf::from).collect(), "{label}");
        assert_eq!(actual.unresolved_rename_from, unresolved_from.into_iter().map(PathBuf::from).collect(), "{label}");
        assert_eq!(actual.unresolved_rename_to, unresolved_to.into_iter().map(PathBuf::from).collect(), "{label}");
        assert!(actual.read.is_empty(), "{label}");
        assert!(actual.unresolved.is_empty(), "{label}");
        assert_eq!(actual.read_loss, None, "{label}");
    }
}

#[test]
fn parse_report_marks_device_rename_source() {
    let actual = parse_report(
        "cwd\tC:\\alias\nrename\t\\dEvIcE\\HarddiskVolume3\\before.txt\tC:\\alias\\resolved_after.txt\n",
        |path, _| (path.to_string_lossy().replace(r"C:\alias", r"D:\real").into(), false),
    );
    let mut expected = report(None, &[], &[], &[]);
    expected.renamed.insert(r"D:\real\resolved_after.txt".into(), r"\dEvIcE\HarddiskVolume3\before.txt".into());
    expected.unresolved_rename_from.insert(r"\dEvIcE\HarddiskVolume3\before.txt".into());
    assert_eq!(actual, expected);
}

#[test]
fn parse_report_marks_device_rename_destination() {
    let actual = parse_report(
        "cwd\tC:\\alias\nrename\tC:\\alias\\resolved_before.txt\t\\Device\\HarddiskVolume3\\after.txt\n",
        |path, _| (path.to_string_lossy().replace(r"C:\alias", r"D:\real").into(), false),
    );
    let mut expected = report(None, &[], &[], &[]);
    expected.renamed.insert(r"\Device\HarddiskVolume3\after.txt".into(), r"D:\real\resolved_before.txt".into());
    expected.unresolved_rename_to.insert(r"\Device\HarddiskVolume3\after.txt".into());
    assert_eq!(actual, expected);
}

#[test]
fn parse_report_keeps_reads_and_names_under_reserved_parents() {
    #[cfg(windows)]
    let root = plain_path::plain(&std::env::temp_dir().canonicalize().unwrap());
    #[cfg(windows)]
    let outside = root.ancestors().last().unwrap().join("nul/file.txt");
    #[cfg(not(windows))]
    let (root, outside) = (PathBuf::from(r"C:\work"), PathBuf::from(r"C:\nul\file.txt"));
    let inside = PathBuf::from(format!(r"{}\nul\file.txt", root.display()));
    let cwd = format!("cwd\t{}\n", root.display());
    for (name, prefix, input, path) in [
        ("inside", "", inside.as_path(), &inside),
        ("outside", "", outside.as_path(), &outside),
        ("relative", cwd.as_str(), Path::new(r"nul\file.txt"), &inside),
    ] {
        let text = format!("{prefix}path\t{0}\nnamed\tcase_one\t{0}\n", input.display());
        let actual = parse_report(&text, key);
        assert_eq!(actual.read_loss, None, "{name}");
        assert_eq!(actual.read.get(path), Some(&Open), "{name}");
        assert_eq!(actual.unresolved, BTreeSet::from([path.clone()]), "{name}");
        assert!(actual.named.get("case_one").is_some_and(|paths| paths.contains(path)), "{name}");
    }
}

#[test]
fn parse_report_keeps_native_device_reads_unresolved_without_keying() {
    let cases = [
        ("canonical", "", r"\Device\HarddiskVolume1\file.txt"),
        ("mixed case with cwd", "cwd\tC:\\work\n", r"\dEvIcE\HarddiskVolume3\file.txt"),
        ("bare without cwd", "", r"\Device\"),
        ("bare with cwd", "cwd\tC:\\work\n", r"\Device\"),
    ];
    let mut failures = Vec::new();
    for (name, cwd, path) in cases {
        let actual = parse_report(&format!("{cwd}path\t{path}\n"), |_, _| ("key-was-called".into(), true));
        let mut expected = report(None, &[(path, Open)], &[], &[]);
        expected.unresolved.insert(path.into());
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn parse_report_keeps_native_device_removes_unresolved_without_keying() {
    let cases = [
        ("canonical", "", r"\Device\HarddiskVolume1\gone.txt"),
        ("mixed case with cwd", "cwd\tC:\\work\n", r"\dEvIcE\HarddiskVolume3\gone.txt"),
        ("bare without cwd", "", r"\Device\"),
        ("bare with cwd", "cwd\tC:\\work\n", r"\Device\"),
    ];
    let mut failures = Vec::new();
    for (name, cwd, path) in cases {
        let actual = parse_report(&format!("{cwd}remove\t{path}\n"), |_, _| ("key-was-called".into(), true));
        let mut expected = report(None, &[], &[], &[]);
        expected.removed.insert(path.into());
        expected.unresolved_removed.insert(path.into());
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn absolute_windows_paths_use_the_injected_key_on_every_host() {
    for path in [r"z:/file", r"\\srv\share\file", "//srv/share/file", r"\\?\Volume{abc}\file", r"\??\Volume{abc}\file"] {
        let actual = parse_report(&format!("path\t{path}\n"), |_, _| (r"D:\resolved".into(), true));
        let mut expected = report(None, &[(r"D:\resolved", Open)], &[], &[]);
        expected.unresolved.insert(r"D:\resolved".into());
        assert_eq!(actual, expected, "{path}");
    }
}

#[test]
fn parse_report_keeps_partial_keys_and_access_kinds_beside_a_lost_read() {
    let actual = parse_report(
        "path\t\nimage\tC:\\alias\\app\nchild\t42\tC:\\alias\\tool\nnamed\tone\tC:\\alias\\a\n\
         named\tone\tC:\\alias\\b\nprobe\tC:\\alias\\b\nlist\tC:\\alias\\c\nwrite\tC:\\alias\\d\nprobe\tC:\\alias\\d\n",
        |path, _| (path.to_string_lossy().replace(r"C:\alias", r"D:\real").into(), true),
    );
    let mut expected = report(
        Some(r"D:\real\app"),
        &[
            (r"D:\real\app", Open), (r"D:\real\tool", Open), (r"D:\real\a", Open),
            (r"D:\real\b", Probe), (r"D:\real\c", List), (r"D:\real\d", Write),
        ],
        &[(42, r"D:\real\tool")],
        &[],
    );
    expected.read_loss = Some(ReadLost);
    expected.named.insert("one".into(), [r"D:\real\a".into(), r"D:\real\b".into()].into());
    expected.unresolved = expected.read.keys().cloned().collect();
    assert_eq!(actual, expected);
}

#[test]
fn parse_report_reads_each_line_kind() {
    let lost = |why| ProcessReport { read_loss: Some(why), ..Default::default() };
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
        ("drive-relative device", "cwd\tC:\\work\npath\tc:nul\n", report(None, &[], &[], &[])),
        ("a relative nul adds no read", "cwd\tC:\\work\npath\tnul\n", report(None, &[], &[], &[])),
        ("a device with an extension adds no read", "path\tC:\\work\\NUL.txt\n", report(None, &[], &[], &[])),
        ("a near miss is still read", "cwd\tC:\\work\npath\tnul1\n", report(None, &[(r"C:\work\nul1", Open)], &[], &[])),
        ("path before any cwd", "path\trel.txt\n", lost(UnknownBase)),
        ("a device-named parent does not filter the path", "path\tnul\\file.txt\n", lost(UnknownBase)),
        ("drive-relative without cwd", "path\tD:rel.txt\n", lost(UnknownBase)),
        ("drive-relative on unknown drive", "cwd\tC:\\work\npath\tD:rel.txt\n", lost(UnknownBase)),
        ("rooted without cwd", "path\t\\top\\file\n", lost(UnknownBase)),
        ("named path without cwd", "named\tthread\trel.txt\n", lost(UnknownBase)),
        ("an empty path is not a relative name", "path\t\n", lost(ReadLost)),
        ("unknown base survives a later loss", "path\trel.txt\npath\t\n", lost(UnknownBase)),
        ("unknown base after another loss", "path\t\npath\trel.txt\n", lost(UnknownBase)),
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
        let actual = parse_report(text, key);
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
        (r"C:\nulx\file.txt", Some(r"C:\nulx\file.txt")),
        ("C:\\work\\", Some(r"C:\work\")),
        (r"C:\work\src\main.rs", Some(r"C:\work\src\main.rs")),
    ] {
        let expected_path = expected_read.map(|path| {
            if path.starts_with(['\\', '/']) || path.as_bytes().get(1) == Some(&b':') {
                path.to_owned()
            } else {
                format!(r"C:\work\{path}")
            }
        });
        let read = expected_path.as_deref().map(|path| (path, Open));
        let expected = report(None, read.as_slice(), &[], &[]);
        let actual = parse_report(&format!("cwd\tC:\\work\npath\t{path}\n"), key);
        if actual != expected {
            failures.push(format!("{path:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
