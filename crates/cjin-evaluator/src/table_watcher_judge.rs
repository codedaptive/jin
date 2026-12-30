use super::{in_walk, table_folder_changed::table_folder_changed, JudgeInputs, TableWatcher};
use crate::{change_time::change_time, watch::{input_path, judge_watch_reports}};
use cjin_rows::{pinned, written_name, Row, RunEvidence, WatchJudge, WatchJudgment, WatchReport, OUT};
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
        let evidence = normalized_evidence(inputs, evidence);
        let mut judgment = WatchJudgment::Kept;
        for raw in reports {
            if judgment != WatchJudgment::Kept && !matches!(raw, WatchReport::Lost { .. }) {
                continue;
            }
            match judge_report(inputs, start, &reads, &evidence, raw) {
                WatchJudgment::Lost => return WatchJudgment::Lost,
                changed @ WatchJudgment::Changed(_) => judgment = changed,
                WatchJudgment::Kept => {}
            }
        }
        judgment
    }
}

fn judge_report(
    inputs: &JudgeInputs<'_>, start: (SystemTime, Instant), reads: &[Row], evidence: &RunEvidence, raw: &WatchReport,
) -> WatchJudgment {
    let direct = report_path(raw).map(|path| normalized(&inputs.top, path));
    let check = |report: &WatchReport| judge_watch_reports(
        &inputs.top, start, reads, evidence, from_ref(report),
        |path| change_time(direct.as_deref().unwrap_or(path)),
        |folder, names, row, run| table_folder_changed(inputs, folder, names, row, run),
    );
    let (Some(path), Some(name)) = (report_path(raw), &direct) else { return check(raw) };
    for logical in inputs.aliases.names(name.clone()) {
        if !in_walk(inputs, &logical) {
            continue;
        }
        match check(&report_at(raw, path, logical)) {
            WatchJudgment::Changed(changed) if changed == *name => return WatchJudgment::Changed(path.to_owned()),
            WatchJudgment::Kept => continue,
            judgment => return judgment,
        }
    }
    WatchJudgment::Kept
}

fn normalized(top: &Path, name: &Path) -> PathBuf {
    let path = top.join(plain_path::plain(name));
    path.to_str().and_then(|text| cjin_cases::outside_name(top, None, text).ok()).unwrap_or(path)
}

fn read_row(inputs: &JudgeInputs<'_>, row: &Row) -> Option<Row> {
    let path = normalized(&inputs.top, input_path(row)?);
    if !in_walk(inputs, &path) {
        return None;
    }
    let name = if row.kind == OUT { path.as_path() } else { path.strip_prefix(&inputs.top).unwrap_or(&path) };
    let name = name.to_str().unwrap_or(&row.name).replace(std::path::MAIN_SEPARATOR, "/");
    let read = Row::new(&row.kind, written_name(&name), &row.hash);
    (!pinned(&read, inputs.tracked)).then_some(read)
}

fn normalized_evidence(inputs: &JudgeInputs<'_>, run: &RunEvidence) -> RunEvidence {
    let names = |name: &PathBuf| inputs.aliases.names(normalized(&inputs.top, name));
    let mut evidence = RunEvidence {
        created: run.created.iter().flat_map(names).collect(),
        removed: run.removed.iter().flat_map(names).collect(),
        unresolved: run.unresolved.iter().flat_map(names).collect(),
        ..RunEvidence::default()
    };
    for (to, from) in &run.renamed {
        let source = normalized(&inputs.top, from);
        evidence.removed.extend(names(from).into_iter().skip(1));
        evidence.renamed.extend(names(to).into_iter().map(|dest| (dest, source.clone())));
    }
    evidence
}

fn report_path(report: &WatchReport) -> Option<&Path> {
    match report {
        WatchReport::Named { path, .. } | WatchReport::Written { path, .. } => Some(path),
        WatchReport::Folder { folder, .. } => Some(folder),
        WatchReport::Lost { folder, .. } => folder.as_deref(),
        WatchReport::CannotWatch { .. } => None,
    }
}

fn report_at<'a>(raw: &'a WatchReport, path: &Path, name: PathBuf) -> Cow<'a, WatchReport> {
    let mut report = Cow::Borrowed(raw);
    if name != path {
        match report.to_mut() {
            WatchReport::Named { path, .. } | WatchReport::Written { path, .. } => *path = name,
            WatchReport::Folder { folder, .. } => *folder = name,
            WatchReport::Lost { folder, .. } => *folder = Some(name),
            WatchReport::CannotWatch { .. } => {}
        }
    }
    report
}
