use crate::{prune_request, PruneContext, Runners};
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_repo::{FileStates, Files, LiveSet, Repository};
use cjin_store::{History, Holder, Observations, SavedRun};
use std::path::{Path, PathBuf};
use store_memory::Memory;

struct Repo(Result<Option<LiveSet>, String>);

impl Repository for Repo {
    fn live_set(&self, _: &Path) -> Result<Option<LiveSet>, String> { self.0.clone() }
    fn files(&self, _: &Path) -> Result<Files, String> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, String> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, String> { unreachable!() }
}

struct Versioned;
impl Runners for Versioned {
    fn runner(&self, _: &str) -> &dyn cjin_runner::Runner { unreachable!() }
    fn versions(&self, kind: &str) -> Vec<(String, String)> {
        if kind == "cargo" { vec![("rustc".into(), "1.80".into())] } else { Vec::new() }
    }
}

struct DefaultVersions;
impl Runners for DefaultVersions {
    fn runner(&self, _: &str) -> &dyn cjin_runner::Runner { unreachable!() }
}

fn config() -> JinConfig {
    let mut config = JinConfig::default();
    config.runners = vec![
        RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec![], program: None },
        RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec![], program: None },
    ];
    config
}

fn live_set() -> LiveSet {
    LiveSet { folders: [PathBuf::from("/work/w1")].into(), commits: ["c1".into()].into() }
}

#[test]
fn live_set_includes_current_folder() {
    let repo = Repo(Ok(Some(live_set())));
    let config = config();
    let request = prune_request(&PruneContext { top: Path::new("/work/top"), config: &config, repo: &repo, runners: &Versioned }).unwrap();
    let live = request.live.unwrap();
    assert_eq!(live.folders.into_iter().collect::<std::collections::BTreeSet<_>>(), [PathBuf::from("/work/top"), PathBuf::from("/work/w1")].into());
    assert_eq!(live.commits, ["c1"]);
    assert_eq!(request.versions, [("rs".into(), vec![("rustc".into(), "1.80".into())]), ("py".into(), vec![])]);
}

macro_rules! absent_live {
    ($name:ident, $answer:expr) => {
        #[test]
        fn $name() {
            let repo = Repo($answer);
            let config = config();
            let request = prune_request(&PruneContext { top: Path::new("/work/top"), config: &config, repo: &repo, runners: &DefaultVersions }).unwrap();
            assert!(request.live.is_none());
            assert_eq!(request.versions, [("rs".into(), vec![]), ("py".into(), vec![])]);
        }
    };
}
absent_live!(live_unavailable, Ok(None));
absent_live!(live_error, Err("not available".into()));

#[test]
fn newest_call_in_top_keeps_its_old_result() {
    let repo = Repo(Ok(Some(live_set())));
    let config = config();
    let store = Memory::default();
    let saved = store.save_run(&SavedRun {
        test: "rs:test", key: "old", rows: &[], duration_ms: 1, platform: "test", outcome: "pass",
        output: "held", caller: "prove", group: None,
    }).unwrap();
    for n in 0..7 {
        store.save_run(&SavedRun {
            test: "rs:test", key: &format!("new-{n}"), rows: &[], duration_ms: 1, platform: "test", outcome: "pass",
            output: "new", caller: "prove", group: None,
        }).unwrap();
    }
    let call = store.start_call(1, 1).unwrap();
    store.close_call(call, Some(&Holder { folder: PathBuf::from("/work/top"), commit: None, results: vec![saved.clone()], receipts: vec![] })).unwrap();
    let request = prune_request(&PruneContext { top: Path::new("/work/top"), config: &config, repo: &repo, runners: &DefaultVersions }).unwrap();
    store.prune(&request).unwrap();
    assert_eq!(store.output_for(&saved).unwrap().as_deref(), Some("held"));
}
