// codechi:test zit
use cjin_procedure::{prune_request, PruneContext, Runners};
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_repo::{CommitAnswer, FileStates, Files, LiveSet, Repository};
use cjin_runner::RunFault;
use cjin_store::{CallKind, CallStart, History, Holder, Observations, SavedRun};
use std::path::{Path, PathBuf};
use store_memory::Memory;

struct Repo(Result<Option<LiveSet>, RunFault>);

impl Repository for Repo {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> {
        Ok(None)
    }

    fn live_set(&self, _: &Path) -> Result<Option<LiveSet>, RunFault> { self.0.clone() }
    fn files(&self, _: &Path) -> Result<Files, RunFault> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
}

struct DefaultVersions;
impl Runners for DefaultVersions {
    fn runner(&self, _: &str) -> &dyn cjin_runner::Runner { unreachable!() }
    fn versions(&self, _: &RunnerConfig, _: &str) -> Option<Vec<(String, String)>> { None }
}

fn config() -> JinConfig {
    JinConfig {
        runners: vec![
            RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec![], program: None },
            RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec![], program: None },
        ],
        ..Default::default()
    }
}

fn live_set() -> LiveSet {
    LiveSet { folders: [PathBuf::from("/work/w1")].into(), commits: ["c1".into()].into() }
}

#[test]
fn newest_call_in_top_keeps_its_old_result() {
    let repo = Repo(Ok(Some(live_set())));
    let config = config();
    let store = Memory::default();
    let saved = store.save_run(&SavedRun {
        test: "rs:test", key: "old", rows: &[], duration_ms: 1, platform: "test", outcome: "pass",
        output: "held", caller: "prove", group: None, reason: None,
    }).unwrap();
    for n in 0..7 {
        store.save_run(&SavedRun {
            test: "rs:test", key: &format!("new-{n}"), rows: &[], duration_ms: 1, platform: "test", outcome: "pass",
            output: "new", caller: "prove", group: None, reason: None,
        }).unwrap();
    }
    store.start_call(&CallStart { pid: 1, started_ms: 1, folder: "/work/top".into(), commit: None, kind: CallKind::Prove }).unwrap();
    store.hold_answered(&[saved.clone()], &[], &[]).unwrap();
    store.close_call(Some(&Holder { folder: PathBuf::from("/work/top"), commit: None, results: vec![saved.clone()], receipts: vec![], listings: vec![] })).unwrap();
    let request = prune_request(&PruneContext { top: Path::new("/work/top"), config: &config, repo: &repo, runners: &DefaultVersions }).unwrap();
    store.prune(&request).unwrap();
    assert_eq!(store.output_for(&saved).unwrap().as_deref(), Some(""));
}
