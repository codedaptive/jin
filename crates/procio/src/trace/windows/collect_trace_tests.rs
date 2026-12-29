use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::trace::windows::collect_trace::collect_trace;
use crate::trace::windows::process_report::ProcessReport;
use crate::{ReadKind, Unseen, UnseenWhy};

const APP: &str = r"C:\tools\app.exe";

fn reads(paths: &[&str]) -> BTreeSet<PathBuf> {
    paths.iter().map(PathBuf::from).collect()
}

fn seen(pid: u32, read: &[&str], children: &[(u32, &str)], unseen: &[(u32, &str)]) -> (u32, ProcessReport) {
    let processes = |list: &[(u32, &str)]| list.iter().map(|(pid, image)| (*pid, PathBuf::from(image))).collect();
    let read = read.iter().map(|path| (PathBuf::from(path), ReadKind::Open)).collect();
    let report = ProcessReport { read, children: processes(children), unseen: processes(unseen), ..Default::default() };
    (pid, report)
}

fn not_injected(programs: &[&str]) -> Vec<Unseen> {
    programs.iter().map(|program| Unseen { program: PathBuf::from(program), why: UnseenWhy::NotInjected }).collect()
}

#[test]
fn collect_trace_unions_removes_and_renames_across_processes() {
    let mut root = seen(100, &[], &[], &[]);
    let mut child = seen(200, &[], &[], &[]);
    root.1.removed = reads(&[r"C:\gone-a", r"C:\resolved"]);
    root.1.renamed = [(r"C:\after-a".into(), r"C:\before-a".into())].into();
    root.1.unresolved_removed = reads(&[r"C:\gone-a"]);
    root.1.unresolved_rename_from = reads(&[r"C:\before-a"]);
    child.1.removed = reads(&[r"C:\gone-b"]);
    child.1.renamed = [(r"C:\after-b".into(), r"C:\before-b".into())].into();
    child.1.unresolved_removed = reads(&[r"C:\gone-b"]);
    child.1.unresolved_rename_to = reads(&[r"C:\after-b"]);
    let (read, unresolved, unseen, removed, renamed, unresolved_removed, unresolved_rename_from, unresolved_rename_to) =
        collect_trace(&[root, child], &[], (100, Path::new(APP)));
    assert_eq!(unresolved_removed, reads(&[r"C:\gone-a", r"C:\gone-b"]));
    assert_eq!(unresolved_rename_from, reads(&[r"C:\before-a"]));
    assert_eq!(unresolved_rename_to, reads(&[r"C:\after-b"]));
    assert_eq!(removed, reads(&[r"C:\gone-a", r"C:\gone-b", r"C:\resolved"]));
    assert_eq!(renamed, [
        (PathBuf::from(r"C:\after-a"), PathBuf::from(r"C:\before-a")),
        (PathBuf::from(r"C:\after-b"), PathBuf::from(r"C:\before-b")),
    ].into());
    assert!(read.is_empty());
    assert!(unresolved.is_empty());
    assert!(unseen.is_empty());
}

#[test]
fn collect_trace_keeps_unresolved_reads_across_processes() {
    let mut root = seen(100, &[r"C:\a", r"C:\b"], &[], &[]);
    let mut child = seen(200, &[r"C:\b", r"C:\c", r"C:\d"], &[], &[]);
    root.1.unresolved = reads(&[r"C:\b"]);
    child.1.unresolved = reads(&[r"C:\c"]);
    let (read, unresolved, unseen, ..) = collect_trace(&[root, child], &[], (100, Path::new(APP)));
    assert_eq!(unresolved, reads(&[r"C:\b", r"C:\c"]));
    assert!(unresolved.is_subset(&read));
    assert!(unseen.is_empty());
}

#[test]
fn collect_trace_unions_reads_and_names_each_process_not_seen() {
    let cases = [
        ("root with no report: the injection failed", vec![], vec![], reads(&[]), not_injected(&[APP])),
        (
            "a lost read still names the reporting process",
            vec![(100, ProcessReport { read_loss: Some(UnseenWhy::ReadLost), ..Default::default() })],
            vec![],
            reads(&[]),
            vec![Unseen { program: APP.into(), why: UnseenWhy::ReadLost }],
        ),
        (
            "an unknown base names the reporting program and keeps its other reads",
            vec![(100, ProcessReport {
                image: Some(APP.into()),
                read_loss: Some(UnseenWhy::UnknownBase),
                read: [(PathBuf::from(r"C:\a"), ReadKind::Open)].into(),
                ..Default::default()
            })],
            vec![(100, Some(PathBuf::from(r"C:\job.exe")))],
            reads(&[r"C:\a"]),
            vec![Unseen { program: APP.into(), why: UnseenWhy::UnknownBase }],
        ),
        (
            "a report's unseen child",
            vec![seen(100, &[r"C:\a"], &[], &[(200, r"C:\x86\old.exe")])],
            vec![],
            reads(&[r"C:\a"]),
            not_injected(&[r"C:\x86\old.exe"]),
        ),
        (
            "a job pid with no report, by its job image",
            vec![seen(100, &[r"C:\a"], &[], &[])],
            vec![(100, Some(PathBuf::from(APP))), (300, Some(PathBuf::from(r"C:\tools\outside.exe")))],
            reads(&[r"C:\a"]),
            not_injected(&[r"C:\tools\outside.exe"]),
        ),
        (
            "a job pid with no image",
            vec![seen(100, &[], &[], &[])],
            vec![(300, None)],
            reads(&[]),
            not_injected(&["process 300"]),
        ),
        (
            "the job image before a report's",
            vec![seen(100, &[], &[(200, r"C:\report.exe")], &[])],
            vec![(200, Some(PathBuf::from(r"C:\job.exe")))],
            reads(&[]),
            not_injected(&[r"C:\job.exe"]),
        ),
        (
            "a report's image when the job has none",
            vec![seen(100, &[], &[(200, r"C:\child.exe")], &[])],
            vec![(200, None)],
            reads(&[]),
            not_injected(&[r"C:\child.exe"]),
        ),
        (
            "reads unioned, every process seen",
            vec![
                seen(100, &[r"C:\a", r"C:\b"], &[(200, r"C:\child.exe")], &[]),
                seen(200, &[r"C:\b", r"C:\c"], &[], &[]),
            ],
            vec![(200, Some(PathBuf::from(r"C:\child.exe")))],
            reads(&[r"C:\a", r"C:\b", r"C:\c"]),
            vec![],
        ),
        (
            "a pid known twice is named once",
            vec![seen(100, &[], &[], &[(300, r"C:\x.exe")]), seen(150, &[], &[], &[(300, r"C:\x.exe")])],
            vec![(300, Some(PathBuf::from(r"C:\x.exe")))],
            reads(&[]),
            not_injected(&[r"C:\x.exe"]),
        ),
        (
            "ordered by pid",
            vec![],
            vec![(500, Some(PathBuf::from(r"C:\e.exe"))), (300, None)],
            reads(&[]),
            not_injected(&[APP, "process 300", r"C:\e.exe"]),
        ),
    ];
    for (name, reports, job, expected_read, expected_unseen) in cases {
        let (read, unresolved, unseen, ..) = collect_trace(&reports, &job, (100, Path::new(APP)));
        assert_eq!(read, expected_read, "{name}: read");
        assert!(unresolved.is_empty(), "{name}: unresolved");
        assert_eq!(unseen, expected_unseen, "{name}: unseen");
    }
}
