// codechi:test zut
use crate::{saving_prune, PruneContext, PruneCut, Runners};
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_repo::{CommitAnswer, FileStates, Files, LiveSet, Repository};
use cjin_runner::{RunFault, StopKind};
use cjin_store::{Live, Prune};
use std::path::{Path, PathBuf};

struct Repo(Result<Option<LiveSet>, RunFault>);

impl Repository for Repo {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> { Ok(None) }
    fn live_set(&self, _: &Path) -> Result<Option<LiveSet>, RunFault> { self.0.clone() }
    fn files(&self, _: &Path) -> Result<Files, RunFault> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
}

struct RunnersWithoutVersions;
impl Runners for RunnersWithoutVersions {
    fn runner(&self, _: &str) -> &dyn cjin_runner::Runner { unreachable!() }
    fn versions(&self, _: &RunnerConfig, _: &str) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn saving_prune_answers_a_cut_with_which_end_cut_it() {
    let config = JinConfig {
        runners: vec![RunnerConfig {
            name: "rs".into(), kind: "cargo".into(), roots: vec!["crates/a".into()], program: None,
        }],
        ..Default::default()
    };
    let rows = [
        ("told ended", Err(RunFault::Stopped(StopKind::Ended, cjin_runner::told_to_stop("git worktree list"))), Err(PruneCut::Told)),
        ("told refused", Err(RunFault::Stopped(StopKind::Refused, cjin_runner::told_to_stop("git worktree list"))), Err(PruneCut::Told)),
        ("bound", Err(RunFault::Stopped(StopKind::Bound, cjin_runner::told_to_stop("git worktree list"))), Err(PruneCut::Bound)),
        ("passed over is no cut", Err(RunFault::Stopped(StopKind::PassedOver, cjin_cases::PASSED_OVER.into())), Ok(Prune { versions: vec![], live: None })),
        ("failed read",Err(RunFault::Failed("git worktree list failed".into())), Ok(Prune { versions: vec![], live: None })),
        ("live", Ok(Some(LiveSet { folders: [PathBuf::from("/work/w1")].into(), commits: ["c1".into()].into() })),
            Ok(Prune { versions: vec![], live: Some(Live {
                folders: vec![PathBuf::from("/work/top"), PathBuf::from("/work/w1")], commits: vec!["c1".into()],
            }) })),
    ];
    for (name, answer, expected) in rows {
        let repo = Repo(answer);
        let result = saving_prune(&PruneContext {
            top: Path::new("/work/top"), config: &config, repo: &repo, runners: &RunnersWithoutVersions,
        });
        assert_eq!(result, expected, "{name}");
    }
}
