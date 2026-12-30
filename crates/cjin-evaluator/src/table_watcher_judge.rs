use super::{in_walk, table_folder_changed::table_folder_changed, JudgeInputs, TableWatcher};
use crate::{change_time::change_time, watch::judge_watch_reports};
use cjin_rows::{pinned, written_name, Row, RunEvidence, WatchJudge, WatchJudgment, WatchReport, LIST, OUT, STAT, WT};
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::slice::from_ref;
use std::time::{Instant, SystemTime};

impl WatchJudge for TableWatcher<'_> {
    fn judge(
        &self,
        start: (SystemTime, Instant),
        reads: &[Row],
        evidence: &RunEvidence,
        reports: &[WatchReport],
    ) -> WatchJudgment {
        if reports.is_empty() {
            return WatchJudgment::Kept;
        }
        let Some(inputs) = &self.inputs else { return WatchJudgment::Lost };
        let reads: Vec<_> = reads.iter().filter_map(|row| read_row(inputs, row)).collect();
        let evidence = normalized_evidence(&inputs.top, evidence);
        let mut judgment = WatchJudgment::Kept;
        for raw in reports {
            if judgment != WatchJudgment::Kept && !matches!(raw, WatchReport::Lost { .. }) {
                continue;
            }
            let Some(report) = normalized_report(inputs, raw) else { continue };
            match judge_watch_reports(
                &inputs.top, start, &reads, &evidence, from_ref(report.as_ref()), change_time,
                |folder, names, row, run| table_folder_changed(inputs, folder, names, row, run),
            ) {
                WatchJudgment::Lost => return WatchJudgment::Lost,
                WatchJudgment::Changed(path) => {
                    judgment = WatchJudgment::Changed(report_path(raw).map_or(path, Path::to_path_buf));
                }
                WatchJudgment::Kept => {}
            }
        }
        judgment
    }
}

fn normalized(top: &Path, name: &Path) -> PathBuf {
    let path = top.join(plain_path::plain(name));
    path.to_str().and_then(|text| cjin_cases::outside_name(top, None, text).ok()).unwrap_or(path)
}

fn read_row(inputs: &JudgeInputs<'_>, row: &Row) -> Option<Row> {
    if !matches!(row.kind.as_str(), WT | STAT | LIST | OUT) {
        return None;
    }
    let path = normalized(&inputs.top, Path::new(&row.name));
    if !in_walk(inputs, &path) {
        return None;
    }
    let name = if row.kind == OUT { path.as_path() } else { path.strip_prefix(&inputs.top).unwrap_or(&path) };
    let name = name.to_str().unwrap_or(&row.name).replace(std::path::MAIN_SEPARATOR, "/");
    let read = Row::new(&row.kind, written_name(&name), &row.hash);
    (!pinned(&read, inputs.tracked)).then_some(read)
}

fn normalized_evidence(top: &Path, run: &RunEvidence) -> RunEvidence {
    let path = |name: &PathBuf| normalized(top, name);
    RunEvidence {
        created: run.created.iter().map(path).collect(),
        removed: run.removed.iter().map(path).collect(),
        renamed: run.renamed.iter().map(|(to, from)| (path(to), path(from))).collect(),
        unresolved: run.unresolved.iter().map(path).collect(),
    }
}

fn report_path(report: &WatchReport) -> Option<&Path> {
    match report {
        WatchReport::Named { path, .. } | WatchReport::Written { path, .. } => Some(path),
        WatchReport::Folder { folder, .. } => Some(folder),
        WatchReport::CannotWatch { .. } | WatchReport::Lost { .. } => None,
    }
}

fn normalized_report<'a>(inputs: &JudgeInputs<'_>, raw: &'a WatchReport) -> Option<Cow<'a, WatchReport>> {
    let mut report = Cow::Borrowed(raw);
    let Some(path) = report_path(raw) else { return Some(report) };
    let name = normalized(&inputs.top, path);
    if !in_walk(inputs, &name) {
        return None;
    }
    if name != path {
        match report.to_mut() {
            WatchReport::Named { path, .. } | WatchReport::Written { path, .. } => *path = name,
            WatchReport::Folder { folder, .. } => *folder = name,
            WatchReport::CannotWatch { .. } | WatchReport::Lost { .. } => {}
        }
    }
    Some(report)
}
