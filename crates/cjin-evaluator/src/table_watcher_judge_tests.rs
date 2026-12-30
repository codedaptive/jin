use super::TableWatcher;
use cjin_rows::{
    CannotWatch, GitListing, GitView, Row, RunEvidence, WatchClock, WatchEvent, WatchEventSource,
    WatchJudge, WatchJudgment, WatchMode, WatchReport, WT,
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
    fn names(&self, folder: &Path) -> Result<GitListing, String> {
        let folder = folder.strip_prefix("/repo").unwrap_or(folder);
        Ok(GitListing::Names(self.0.iter().filter_map(|path| {
            Path::new(path).strip_prefix(folder).ok()?.components().next()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
        }).collect()))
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

enum ListingAtSettle {
    Absent,
    Names(&'static [&'static str]),
}

impl GitView for ListingAtSettle {
    fn names(&self, folder: &Path) -> Result<GitListing, String> {
        match self {
            Self::Absent => Ok(GitListing::Absent),
            Self::Names(paths) => Git(paths).names(folder),
        }
    }
}

fn judge_listing_transition(before: &str, listing: ListingAtSettle, snapshot: &[&str], expected: WatchJudgment) {
    let start = Instant::now();
    let clock = Clock(start);
    let tracked = BTreeSet::new();
    let watcher = TableWatcher::new(WatchMode::Directories, &Source, &clock)
        .judging(Path::new("/repo"), &listing, &tracked, None);
    let report = WatchReport::Folder {
        received: start + Duration::from_millis(1),
        folder: "/repo/transient".into(),
        names: Ok(snapshot.iter().map(|name| (*name).to_owned()).collect()),
    };
    assert_eq!(watcher.judge(
        (SystemTime::UNIX_EPOCH, start),
        &[Row::new(cjin_rows::LIST, "transient", before)],
        &RunEvidence::default(),
        &[report],
    ), expected);
}

macro_rules! listing_transition {
    ($name:ident, $before:expr, $listing:expr, $snapshot:expr, $expected:expr) => {
        #[test]
        fn $name() { judge_listing_transition($before, $listing, $snapshot, $expected); }
    };
}

listing_transition!(judge_listing_transition_external_folder_came_and_went,
    cjin_rows::ABSENT, ListingAtSettle::Absent, &[], WatchJudgment::Kept);
listing_transition!(judge_listing_transition_names_to_absent,
    &cjin_tree::names_hash([("x", None)]), ListingAtSettle::Absent, &[],
    WatchJudgment::Changed("/repo/transient".into()));
listing_transition!(judge_listing_transition_absent_to_names,
    cjin_rows::ABSENT, ListingAtSettle::Names(&["transient/x"]), &["x"],
    WatchJudgment::Changed("/repo/transient".into()));
listing_transition!(judge_listing_transition_absent_to_empty_nonroot,
    cjin_rows::ABSENT, ListingAtSettle::Names(&[]), &[], WatchJudgment::Kept);

#[test]
fn judge_listing_transition_passed_over_children_store_absent_and_keep() {
    let paths = ["transient/__pycache__/entry.pyc".to_owned()];
    let tree = cjin_tree::CommitTree::from_paths(paths.iter());
    let evaluator = crate::Evaluator::with_visible(Path::new("/repo"), tree, &BTreeSet::new());
    let row = cjin_rows::RowSource::now(&evaluator, cjin_rows::LIST, "transient");

    judge_listing_transition(&row.hash, ListingAtSettle::Names(&[]), &[], WatchJudgment::Kept);
    assert_eq!(row.hash, "-");
}
