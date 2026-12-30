use super::judge_watch_reports;
use cjin_rows::{Row, RunEvidence, WatchJudgment, WatchReport, ABSENT, LIST, OUT, STAT, WT};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Case {
    start: SystemTime,
    reads: Vec<Row>,
    evidence: RunEvidence,
    reports: Vec<WatchReport>,
    changed_at: Option<SystemTime>,
    folder_changed: bool,
    folder_calls: usize,
    expected: WatchJudgment,
}

impl Default for Case {
    fn default() -> Self {
        Self {
            start: UNIX_EPOCH + Duration::from_millis(100_500),
            reads: vec![Row::new(WT, "src/a", "before")],
            evidence: RunEvidence::default(),
            reports: Vec::new(),
            changed_at: None,
            folder_changed: false,
            folder_calls: 0,
            expected: WatchJudgment::Kept,
        }
    }
}

fn written(t: Instant, path: &str, offset_ms: u64) -> WatchReport {
    WatchReport::Written { received: t + Duration::from_millis(offset_ms), path: path.into() }
}

fn named(t: Instant, path: &str, offset_ms: u64) -> WatchReport {
    WatchReport::Named { received: t + Duration::from_millis(offset_ms), path: path.into() }
}

fn folder(t: Instant, path: &str) -> WatchReport {
    WatchReport::Folder {
        received: t + Duration::from_millis(1),
        folder: path.into(),
        names: Ok(["a".to_string(), "own".to_string()].into()),
    }
}

fn lost(t: Instant, since_ms: u64, received_ms: u64) -> WatchReport {
    WatchReport::Lost {
        since: t + Duration::from_millis(since_ms),
        received: t + Duration::from_millis(received_ms),
        folder: None,
    }
}

fn changed(path: &str) -> WatchJudgment {
    WatchJudgment::Changed(path.into())
}

fn check(case: Case, start: Instant) {
    let calls = Cell::new(0);
    let result = judge_watch_reports(
        Path::new("/repo"), (case.start, start), &case.reads, &case.evidence, &case.reports,
        |_| case.changed_at,
        |path, names, row, evidence| {
            calls.set(calls.get() + 1);
            assert_eq!(path, Path::new("/repo/src"));
            assert_eq!(names, &Ok(BTreeSet::from(["a".to_string(), "own".to_string()])));
            assert_eq!(row, &case.reads[0]);
            assert_eq!(evidence, &case.evidence);
            case.folder_changed
        },
    );
    assert_eq!(result, case.expected);
    assert_eq!(calls.get(), case.folder_calls);
}

macro_rules! cases {
    ($( $name:ident: $case:expr ),* $(,)?) => {
        $(#[test]
        fn $name() {
            let start = Instant::now();
            let make: fn(Instant) -> Case = $case;
            check(make(start), start);
        })*
    };
}

cases! {
    transient_write: |t| Case { reports: vec![written(t, "/repo/src/a", 1)], expected: changed("/repo/src/a"), ..Case::default() },
    receipt_before_start: |t| Case { reports: vec![WatchReport::Written { received: t - Duration::from_millis(1), path: "/repo/src/a".into() }], ..Case::default() },
    receipt_at_start: |t| Case { reports: vec![written(t, "/repo/src/a", 0)], ..Case::default() },
    receipt_after_start: |t| Case { reports: vec![written(t, "/repo/src/a", 1)], expected: changed("/repo/src/a"), ..Case::default() },
    late_receipt: |t| Case { reports: vec![written(t, "/repo/src/a", 60_000)], expected: changed("/repo/src/a"), ..Case::default() },
    unrelated_path: |t| Case { reports: vec![written(t, "/repo/src/b", 1)], ..Case::default() },
    fine_just_before_margin: |t| Case { reports: vec![written(t, "/repo/src/a", 1)], changed_at: Some(UNIX_EPOCH + Duration::from_millis(100_399)), ..Case::default() },
    fine_margin_boundary: |t| Case { reports: vec![written(t, "/repo/src/a", 1)], changed_at: Some(UNIX_EPOCH + Duration::from_millis(100_400)), expected: changed("/repo/src/a"), ..Case::default() },
    coarse_just_before_margin: |t| Case { start: UNIX_EPOCH + Duration::from_millis(102_001), reports: vec![written(t, "/repo/src/a", 1)], changed_at: Some(UNIX_EPOCH + Duration::from_secs(100)), ..Case::default() },
    coarse_margin_boundary: |t| Case { start: UNIX_EPOCH + Duration::from_secs(102), reports: vec![written(t, "/repo/src/a", 1)], changed_at: Some(UNIX_EPOCH + Duration::from_secs(100)), expected: changed("/repo/src/a"), ..Case::default() },
    named_ignores_old_ctime: |t| Case { reports: vec![named(t, "/repo/src/a", 1)], changed_at: Some(UNIX_EPOCH + Duration::from_secs(1)), expected: changed("/repo/src/a"), ..Case::default() },
    own_name: |t| Case { reports: vec![named(t, "/repo/src/a", 1)], evidence: RunEvidence { created: [PathBuf::from("/repo/src/a")].into(), ..Default::default() }, ..Case::default() },
    own_removed_read_name: |t| Case {
        reports: vec![named(t, "/repo/src/a", 1)],
        evidence: RunEvidence { removed: ["/repo/src/a".into()].into(), ..Default::default() }, ..Case::default()
    },
    own_rename_from_read_name: |t| Case {
        reports: vec![named(t, "/repo/src/a", 1)],
        evidence: RunEvidence { renamed: [("/repo/src/a".into(), "/repo/src/b".into())].into(), ..Default::default() }, ..Case::default()
    },
    own_rename_to_read_name: |t| Case {
        reports: vec![named(t, "/repo/src/a", 1)],
        evidence: RunEvidence { renamed: [("/repo/src/b".into(), "/repo/src/a".into())].into(), ..Default::default() }, ..Case::default()
    },
    own_created_list_name: |t| Case {
        reads: vec![Row::new(LIST, "src", "listed")], reports: vec![named(t, "/repo/src/a", 1)],
        evidence: RunEvidence { created: ["/repo/src/a".into()].into(), ..Default::default() }, ..Case::default()
    },
    own_removed_list_name: |t| Case {
        reads: vec![Row::new(LIST, "src", "listed")], reports: vec![named(t, "/repo/src/a", 1)],
        evidence: RunEvidence { removed: ["/repo/src/a".into()].into(), ..Default::default() }, ..Case::default()
    },
    own_rename_from_list_name: |t| Case {
        reads: vec![Row::new(LIST, "src", "listed")], reports: vec![named(t, "/repo/src/a", 1)],
        evidence: RunEvidence { renamed: [("/repo/src/a".into(), "/repo/src/b".into())].into(), ..Default::default() }, ..Case::default()
    },
    own_rename_to_list_name: |t| Case {
        reads: vec![Row::new(LIST, "src", "listed")], reports: vec![named(t, "/repo/src/a", 1)],
        evidence: RunEvidence { renamed: [("/repo/src/b".into(), "/repo/src/a".into())].into(), ..Default::default() }, ..Case::default()
    },
    unresolved_name: |t| Case { reports: vec![named(t, "/repo/src/a", 1)], evidence: RunEvidence { created: [PathBuf::from("/repo/src/a")].into(), unresolved: [PathBuf::from("/repo/src/a")].into(), ..Default::default() }, expected: changed("/repo/src/a"), ..Case::default() },
    other_own_name: |t| Case { reports: vec![named(t, "/repo/src/a", 1)], evidence: RunEvidence { created: [PathBuf::from("/repo/src/b")].into(), ..Default::default() }, expected: changed("/repo/src/a"), ..Case::default() },
    loss_after_run_start: |t| Case { reports: vec![lost(t, 1, 1000)], expected: WatchJudgment::Lost, ..Case::default() },
    loss_started_before_run: |t| Case { reports: vec![WatchReport::Lost { since: t - Duration::from_millis(1), received: t + Duration::from_millis(1), folder: None }], expected: WatchJudgment::Lost, ..Case::default() },
    loss_receipt_at_start: |t| Case { reports: vec![lost(t, 0, 0)], ..Case::default() },
    named_loss_at_folder: |t| Case {
        reads: vec![Row::new(WT, "src", "before")],
        reports: vec![WatchReport::Lost { since: t, received: t + Duration::from_millis(1), folder: Some("/repo/src".into()) }],
        expected: WatchJudgment::Lost, ..Case::default()
    },
    named_loss_below_folder: |t| Case {
        reads: vec![Row::new(WT, "src/deep/a", "before")],
        reports: vec![WatchReport::Lost { since: t, received: t + Duration::from_millis(1), folder: Some("/repo/src".into()) }],
        expected: WatchJudgment::Lost, ..Case::default()
    },
    named_loss_sibling_prefix: |t| Case {
        reads: vec![Row::new(WT, "src-other/a", "before")],
        reports: vec![WatchReport::Lost { since: t, received: t + Duration::from_millis(1), folder: Some("/repo/src".into()) }],
        ..Case::default()
    },
    named_loss_absolute_outside_input: |t| Case {
        reads: vec![Row::new(OUT, "/external/deep/a", "before")],
        reports: vec![WatchReport::Lost { since: t, received: t + Duration::from_millis(1), folder: Some("/external".into()) }],
        expected: WatchJudgment::Lost, ..Case::default()
    },
    named_loss_no_covered_input: |t| Case {
        reads: vec![Row::new(WT, "other/a", "before"), Row::new(OUT, "/external/a", "before")],
        reports: vec![WatchReport::Lost { since: t, received: t + Duration::from_millis(1), folder: Some("/repo/src".into()) }],
        ..Case::default()
    },
    named_loss_ignores_non_path_rows: |t| Case {
        reads: vec![Row::new(cjin_rows::ENV, "src/a", "value")],
        reports: vec![WatchReport::Lost { since: t, received: t + Duration::from_millis(1), folder: Some("/repo/src".into()) }],
        ..Case::default()
    },
    named_loss_no_reads: |t| Case {
        reads: vec![],
        reports: vec![WatchReport::Lost { since: t, received: t + Duration::from_millis(1), folder: Some("/repo".into()) }],
        ..Case::default()
    },
    global_loss_no_reads: |t| Case {
        reads: vec![], reports: vec![lost(t, 0, 1)], expected: WatchJudgment::Lost, ..Case::default()
    },
    named_loss_received_before_run: |t| Case {
        reports: vec![WatchReport::Lost { since: t - Duration::from_millis(2), received: t - Duration::from_millis(1), folder: Some("/repo/src".into()) }],
        ..Case::default()
    },
    loss_precedes_change: |t| Case { reports: vec![named(t, "/repo/src/a", 1), lost(t, 2, 3)], expected: WatchJudgment::Lost, ..Case::default() },
    first_changed: |t| Case { reads: vec![Row::new(WT, "src/a", "a"), Row::new(WT, "src/b", "b")], reports: vec![named(t, "/repo/src/b", 1), named(t, "/repo/src/a", 2)], expected: changed("/repo/src/b"), ..Case::default() },
    listed_folder_changed: |t| Case { reads: vec![Row::new(LIST, "src", "listed")], reports: vec![folder(t, "/repo/src")], folder_changed: true, folder_calls: 1, expected: changed("/repo/src"), ..Case::default() },
    listed_folder_kept: |t| Case { reads: vec![Row::new(LIST, "src", "listed")], evidence: RunEvidence { created: [PathBuf::from("/repo/src/own")].into(), ..Default::default() }, reports: vec![folder(t, "/repo/src")], folder_calls: 1, ..Case::default() },
    read_parent_folder: |t| Case { reports: vec![folder(t, "/repo/src")], folder_changed: true, folder_calls: 1, expected: changed("/repo/src"), ..Case::default() },
    unrelated_folder: |t| Case { reads: vec![Row::new(LIST, "other", "listed")], reports: vec![folder(t, "/repo/src")], ..Case::default() },
    outside_folder: |t| Case { reads: vec![Row::new(OUT, "/repo", "names:abc")], reports: vec![folder(t, "/repo/src")], folder_changed: true, folder_calls: 1, expected: changed("/repo/src"), ..Case::default() },
    write_not_a_name: |t| Case {
        reads: vec![Row::new(LIST, "src", "listed")], reports: vec![written(t, "/repo/src/a", 1)], ..Case::default()
    },
    other_name_in_own_folder: |t| Case {
        reads: vec![Row::new(LIST, "src", "listed")], reports: vec![named(t, "/repo/src/a", 1)],
        evidence: RunEvidence { created: ["/repo/src/b".into()].into(), ..Default::default() },
        expected: changed("/repo/src/a"), ..Case::default()
    },
    own_absent_write: |t| Case {
        reads: vec![Row::new(STAT, "src/a", ABSENT)], reports: vec![written(t, "/repo/src/a", 1)],
        evidence: RunEvidence { created: ["/repo/src/a".into()].into(), ..Default::default() }, ..Case::default()
    },
    own_recreation_of_read_file: |t| Case {
        reports: vec![written(t, "/repo/src/a", 1)],
        evidence: RunEvidence { created: ["/repo/src/a".into()].into(), ..Default::default() },
        expected: changed("/repo/src/a"), ..Case::default()
    },
    absent_read_does_not_excuse_existing_stat: |t| Case {
        reads: vec![Row::new(WT, "src/a", ABSENT), Row::new(STAT, "src/a", "f")],
        reports: vec![written(t, "/repo/src/a", 1)],
        evidence: RunEvidence { created: ["/repo/src/a".into()].into(), ..Default::default() },
        expected: changed("/repo/src/a"), ..Case::default()
    },
    stat_parent: |t| Case {
        reads: vec![Row::new(STAT, "src/a", ABSENT)], reports: vec![folder(t, "/repo/src")],
        folder_calls: 1, ..Case::default()
    },
    grandparent_not_matched: |t| Case { reports: vec![folder(t, "/repo")], ..Case::default() },
    outside_file_parent: |t| Case {
        reads: vec![Row::new(OUT, "/repo/src/a", "file")], reports: vec![folder(t, "/repo/src")],
        folder_calls: 1, ..Case::default()
    },
}

#[test]
fn only_the_post_start_snapshot_reaches_each_matching_input() {
    let start = Instant::now();
    let reads = [Row::new(LIST, "src", "listed"), Row::new(WT, "src/a", "before")];
    let reports = [
        WatchReport::Folder { received: start, folder: "/repo/src".into(), names: Ok(BTreeSet::new()) },
        WatchReport::Folder {
            received: start + Duration::from_millis(1), folder: "/repo/src".into(), names: Err("unreadable".into()),
        },
    ];
    let mut judged = Vec::new();
    let result = judge_watch_reports(
        Path::new("/repo"), (UNIX_EPOCH, start), &reads, &RunEvidence::default(), &reports,
        |_| unreachable!(),
        |_, names, row, _| {
            assert_eq!(names, &Err("unreadable".into()));
            judged.push(row.kind.clone());
            row.kind == WT
        },
    );
    assert_eq!(judged, [LIST, WT]);
    assert_eq!(result, changed("/repo/src"));
}
