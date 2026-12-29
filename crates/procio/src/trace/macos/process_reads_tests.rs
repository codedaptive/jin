use super::{process_reads::processes, report_record::ReportRecord};
use crate::ReadKind;
use std::path::PathBuf;

#[test]
fn processes_keep_the_strongest_kind_per_pid() {
    let path = PathBuf::from("/work/script");
    let read = |kind| ReportRecord::Read { path: path.clone(), kind, unresolved: false };
    let exec = || ReportRecord::Exec { pid: 1, program: path.clone() };
    let tool = || ReportRecord::Tool { pid: 1, original: path.clone(), copy: Ok("/copy".into()) };
    let rows = [
        ("write then exec", vec![(1, vec![read(ReadKind::Write), exec()])], 1, Some(ReadKind::Write)),
        ("create then tool", vec![(1, vec![read(ReadKind::Create), tool()])], 1, Some(ReadKind::Create)),
        ("exec alone", vec![(1, vec![exec()])], 1, Some(ReadKind::Open)),
        ("separate pids", vec![(1, vec![read(ReadKind::Write)]), (2, vec![ReportRecord::Exec {
            pid: 2, program: path.clone(),
        }])], 2, Some(ReadKind::Open)),
    ];
    for (label, reports, pid, expected) in rows {
        assert_eq!(processes(&reports)[&pid].paths.get(&path).copied(), expected, "{label}");
    }
}

#[test]
fn processes_keep_removes_and_renames_with_their_pid() {
    for (label, records, removed, renamed) in [
        ("remove", vec![ReportRecord::Remove { path: "/w/gone".into(), unresolved: false }],
            vec!["/w/gone"], vec![]),
        ("rename", vec![ReportRecord::Rename {
            from: "/w/before".into(), to: "/w/after".into(), unresolved_from: false, unresolved_to: false,
        }], vec![], vec![("/w/after", "/w/before")]),
    ] {
        let result = processes(&[(1, records), (2, vec![])]);
        let first = &result[&1];
        assert_eq!(first.removed, removed.into_iter().map(PathBuf::from).collect(), "{label}");
        assert_eq!(first.renamed, renamed.into_iter().map(|(to, from)| (to.into(), from.into())).collect(), "{label}");
        assert!(first.paths.is_empty(), "{label}");
        assert!(first.unresolved.is_empty(), "{label}");
        assert!(result[&2].removed.is_empty(), "{label}");
        assert!(result[&2].renamed.is_empty(), "{label}");
    }
}

#[test]
fn unresolved_changes_keep_each_partial_name_only_on_the_owning_process() {
    use crate::process_reads::ProcessReads;

    let records = vec![
        ReportRecord::Remove { path: "/loop/gone".into(), unresolved: true },
        ReportRecord::Remove { path: "/w/gone".into(), unresolved: false },
        ReportRecord::Rename {
            from: "/loop/a".into(), to: "/w/b".into(), unresolved_from: true, unresolved_to: false,
        },
        ReportRecord::Rename {
            from: "/w/c".into(), to: "/loop/d".into(), unresolved_from: false, unresolved_to: true,
        },
    ];
    let result = processes(&[(1, records), (2, vec![])]);
    assert_eq!(result[&1], ProcessReads {
        removed: ["/loop/gone".into(), "/w/gone".into()].into(),
        renamed: [("/w/b".into(), "/loop/a".into()), ("/loop/d".into(), "/w/c".into())].into(),
        unresolved_removed: ["/loop/gone".into()].into(),
        unresolved_rename_from: ["/loop/a".into()].into(),
        unresolved_rename_to: ["/loop/d".into()].into(),
        ..Default::default()
    });
    assert_eq!(result[&2], ProcessReads::default());
}

#[test]
fn unresolved_reads_stay_with_their_process_and_thread() {
    let path = PathBuf::from("/w/loop/child");
    let reports = [
        (1, vec![
            ReportRecord::Read { path: path.clone(), kind: ReadKind::List, unresolved: true },
            ReportRecord::Named { thread: "worker".into(), path: path.clone() },
            ReportRecord::Read { path: path.clone(), kind: ReadKind::Probe, unresolved: true },
        ]),
        (2, vec![ReportRecord::Read { path: path.clone(), kind: ReadKind::Open, unresolved: false }]),
    ];
    let result = processes(&reports);
    let first = &result[&1];
    assert_eq!(first.paths.get(&path), Some(&ReadKind::List));
    assert_eq!(first.unresolved, std::collections::BTreeSet::from([path.clone()]));
    assert_eq!(first.named["worker"], std::collections::BTreeSet::from([path]));
    assert!(result[&2].unresolved.is_empty());
}

#[test]
fn image_is_the_program_the_process_last_became() {
    let start = |exe: &str| ReportRecord::Start { ppid: 1, exe: exe.into() };
    let exec = |pid, base: &str, program: &str| ReportRecord::Exec { pid, program: PathBuf::from(base).join(program) };
    let rows = [
        ("exec of an untraced program", vec![exec(7, "", "/bin/cp")], "/bin/cp"),
        ("exec of a traced program", vec![
            exec(7, "", "/opt/bin/python3.15"), start("/opt/Python.app/Contents/MacOS/Python"),
        ], "/opt/Python.app/Contents/MacOS/Python"),
        ("failed exec", vec![exec(7, "", "/w/missing"), ReportRecord::ExecFailed], "/usr/bin/Python"),
        ("spawn of another process", vec![exec(8, "", "/bin/cp")], "/usr/bin/Python"),
        ("exec of a relative program", vec![exec(7, "/bin", "cp")], "/bin/cp"),
    ];
    for (label, after, expected) in rows {
        let records = std::iter::once(start("/usr/bin/Python")).chain(after).collect();
        assert_eq!(processes(&[(7, records)])[&7].image, PathBuf::from(expected), "{label}");
    }
}
