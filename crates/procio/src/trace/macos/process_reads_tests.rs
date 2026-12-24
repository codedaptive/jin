use super::{process_reads::processes, report_record::ReportRecord};
use crate::ReadKind;
use std::path::PathBuf;

#[test]
fn processes_keep_the_strongest_kind_per_pid() {
    let base = PathBuf::from("/work");
    let path = base.join("script");
    let read = |kind| ReportRecord::Read { base: base.clone(), path: "script".into(), kind };
    let exec = || ReportRecord::Exec { pid: 1, program: "script".into(), base: base.clone() };
    let tool = || ReportRecord::Tool { pid: 1, original: path.clone(), copy: Ok("/copy".into()) };
    let rows = [
        ("write then exec", vec![(1, vec![read(ReadKind::Write), exec()])], 1, Some(ReadKind::Write)),
        ("create then tool", vec![(1, vec![read(ReadKind::Create), tool()])], 1, Some(ReadKind::Create)),
        ("exec alone", vec![(1, vec![exec()])], 1, Some(ReadKind::Open)),
        ("separate pids", vec![(1, vec![read(ReadKind::Write)]), (2, vec![ReportRecord::Exec {
            pid: 2, program: "script".into(), base: base.clone(),
        }])], 2, Some(ReadKind::Open)),
    ];
    for (label, reports, pid, expected) in rows {
        assert_eq!(processes(&reports)[&pid].paths.get(&path).copied(), expected, "{label}");
    }
}
