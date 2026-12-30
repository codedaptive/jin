use super::TableWatcher;
use cjin_rows::{
    CannotWatch, GitView, Row, RunEvidence, WatchClock, WatchEvent, WatchEventSource, WatchJudge,
    WatchJudgment, WatchMode, WatchReport, WT,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

struct Clock(Instant);

impl WatchClock for Clock {
    fn now(&self) -> Instant { self.0 }
}

struct Source;

impl WatchEventSource for Source {
    fn start(&self, _: WatchMode, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn try_next(&self, _: Instant) -> Option<WatchEvent> { unreachable!() }
    fn next_until(&self, _: Instant) -> Option<WatchEvent> { unreachable!() }
}

struct Git(&'static [&'static str]);

impl GitView for Git {
    fn names(&self, folder: &Path) -> Result<BTreeSet<String>, String> {
        let folder = folder.strip_prefix("/repo").unwrap_or(folder);
        Ok(self.0.iter().filter_map(|path| {
            Path::new(path).strip_prefix(folder).ok()?.components().next()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
        }).collect())
    }
}

struct Case {
    read: &'static str,
    report: &'static str,
    made: Option<&'static str>,
    visible: &'static [&'static str],
    tracked: &'static [&'static str],
    changed: bool,
}

fn judge(case: Case) {
    let start = Instant::now();
    let clock = Clock(start);
    let git = Git(case.visible);
    let tracked = case.tracked.iter().map(|name| (*name).to_owned()).collect();
    let source = Source;
    let watcher = TableWatcher::new(WatchMode::Files, &source, &clock)
        .judging(Path::new("/repo"), &git, &tracked, None);
    let evidence = RunEvidence {
        created: case.made.into_iter().map(PathBuf::from).collect(),
        ..RunEvidence::default()
    };
    let report = WatchReport::Named {
        received: start + Duration::from_millis(1),
        path: case.report.into(),
    };
    let expected = if case.changed {
        WatchJudgment::Changed(case.report.into())
    } else {
        WatchJudgment::Kept
    };
    assert_eq!(
        watcher.judge((SystemTime::UNIX_EPOCH, start), &[Row::new(WT, case.read, "before")], &evidence, &[report]),
        expected,
    );
}

#[test]
fn judge_loss_uses_written_names_and_only_inputs_in_the_walk() {
    let start = Instant::now();
    let clock = Clock(start);
    let tracked = BTreeSet::from(["Cargo.lock".to_owned()]);
    let watcher = TableWatcher::new(WatchMode::Directories, &Source, &clock)
        .judging(Path::new("/repo"), &Git(&[]), &tracked, None);
    for (folder, read, expected) in [
        ("tmp/../src", "src/deep/a", WatchJudgment::Lost),
        ("/repo/src/../other", "src/a", WatchJudgment::Kept),
        ("/repo/target", "target/generated", WatchJudgment::Kept),
        (".", "Cargo.lock", WatchJudgment::Kept),
    ] {
        let report = WatchReport::Lost {
            since: start, received: start + Duration::from_millis(1), folder: Some(folder.into()),
        };
        assert_eq!(watcher.judge(
            (SystemTime::UNIX_EPOCH, start), &[Row::new(WT, read, "before")], &RunEvidence::default(), &[report],
        ), expected, "{folder} covering {read}");
    }
}

macro_rules! cases {
    ($($name:ident: $case:expr),* $(,)?) => {
        $(#[test] fn $name() { judge($case); })*
    };
}

cases! {
    judge_tracked_lock_is_passed_over: Case {
        read: "Cargo.lock", report: "/repo/Cargo.lock", made: None,
        visible: &["Cargo.lock"], tracked: &["Cargo.lock"], changed: false,
    },
    judge_untracked_lock_is_an_input: Case {
        read: "Cargo.lock", report: "/repo/Cargo.lock", made: None,
        visible: &["Cargo.lock"], tracked: &[], changed: true,
    },
    judge_normalizes_read_path: Case {
        read: "src/../src/a.rs", report: "/repo/src/a.rs", made: None,
        visible: &["src/a.rs"], tracked: &["src/a.rs"], changed: true,
    },
    judge_normalizes_report_path: Case {
        read: "src/a.rs", report: "/repo/src/../src/a.rs", made: None,
        visible: &["src/a.rs"], tracked: &["src/a.rs"], changed: true,
    },
    judge_normalizes_own_evidence: Case {
        read: "src/a.rs", report: "/repo/src/a.rs", made: Some("/repo/src/../src/a.rs"),
        visible: &["src/a.rs"], tracked: &["src/a.rs"], changed: false,
    },
    judge_does_not_pass_over_an_ordinary_tracked_file: Case {
        read: "src/a.rs", report: "/repo/src/a.rs", made: None,
        visible: &["src/a.rs"], tracked: &["src/a.rs"], changed: true,
    },
}
