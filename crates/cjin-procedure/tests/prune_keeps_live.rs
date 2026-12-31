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
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::plain(&tmp.path().canonicalize().unwrap());
    let repo = Repo(Ok(Some(live_set())));
    let config = config();
    let store = Memory::default();
    let saved = store.save_run(&SavedRun {
        test: "rs:test", key: "old", rows: &[], duration_ms: Some(1), platform: "test", outcome: "pass",
        output: "held", caller: "prove", group: None, reason: None,
    }, &[]).unwrap();
    for n in 0..7 {
        store.save_run(&SavedRun {
            test: "rs:test", key: &format!("new-{n}"), rows: &[], duration_ms: Some(1), platform: "test", outcome: "pass",
            output: "new", caller: "prove", group: None, reason: None,
        }, &[]).unwrap();
    }
    store.start_call(&CallStart { pid: 1, started_ms: 1, folder: top.clone(), commit: None, kind: CallKind::Prove }).unwrap();
    store.hold_answered(&[saved.clone()], &[], &[]).unwrap();
    store.close_call(Some(&Holder { folder: top.clone(), commit: None, results: vec![saved.clone()], receipts: vec![], listings: vec![] })).unwrap();
    let request = prune_request(&PruneContext { top: &top, config: &config, repo: &repo, runners: &DefaultVersions }).unwrap();
    store.prune(&request).unwrap();
    assert_eq!(store.output_for(&saved).unwrap().as_deref(), Some(""));
}

#[cfg(unix)]
macro_rules! prune_link_cases {
    ($( $name:ident: ($top:literal, $expected:literal) ),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            use std::os::unix::fs::symlink;

            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path().canonicalize().unwrap();
            std::fs::create_dir(root.join("real")).unwrap();
            symlink(root.join("real"), root.join("link")).unwrap();
            let top = root.join($top);
            let repo = Repo(Ok(Some(live_set())));
            let config = config();
            let request = prune_request(&PruneContext { top: &top, config: &config, repo: &repo, runners: &DefaultVersions }).unwrap();
            let folders: std::collections::BTreeSet<_> = request.live.unwrap().folders.into_iter().collect();
            assert_eq!(folders, [PathBuf::from("/work/w1"), root.join($expected)].into());
        }
    )+};
}

#[cfg(unix)]
prune_link_cases! {
    prune_request_resolves_parent_of_missing_top: ("link/missing", "real/missing"),
    prune_request_resolves_final_link_top: ("link", "real"),
}

#[cfg(windows)]
#[test]
fn prune_request_keeps_the_canonical_top_in_plain_form() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().join("work");
    std::fs::create_dir(&top).unwrap();
    let verbatim = top.canonicalize().unwrap();
    assert_ne!(top, verbatim, "fixture must distinguish plain and verbatim paths");
    let repo = Repo(Ok(Some(live_set())));
    let config = config();
    let request = prune_request(&PruneContext { top: &verbatim, config: &config, repo: &repo, runners: &DefaultVersions }).unwrap();
    let folders = request.live.unwrap().folders;
    assert!(folders.contains(&top), "canonical top must be plain: {folders:?}");
    assert!(!folders.contains(&verbatim));
}
