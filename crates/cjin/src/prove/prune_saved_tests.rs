// codechi:test zut
use super::prune_saved::prune_saved;
use crate::store_call::{CallKind, StoreCall};
use cjin_cases::JinConfig;
use cjin_procedure::{PruneContext, Runners};
use cjin_repo::{FileStates, Files, LiveSet, Repository};
use cjin_rows::Row;
use cjin_store::{Faults, Finding, History, Invocation, PendingTests, Prune};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

struct Repo(Result<Option<LiveSet>, String>);

impl Repository for Repo {
    fn live_set(&self, _: &Path) -> Result<Option<LiveSet>, String> { self.0.clone() }
    fn files(&self, _: &Path) -> Result<Files, String> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, String> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, String> { unreachable!() }
}

struct NoRunners;
impl Runners for NoRunners {
    fn runner(&self, _: &str) -> &dyn cjin_runner::Runner { unreachable!() }
}

struct Pruning(RefCell<Vec<Option<Vec<String>>>>, Result<(), String>);

impl History for Pruning {
    fn pending_of(&self, _: &[String]) -> Result<PendingTests, String> { unreachable!() }
    fn save_pending(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> { unreachable!() }
    fn clear_pending(&self, _: &[&str]) -> Result<(), String> { unreachable!() }
    fn update_faults(&self, _: &[&str], _: &Faults) -> Result<Faults, String> { unreachable!() }
    fn save_findings(&self, _: &[Finding]) -> Result<(), String> { unreachable!() }
    fn save_invocation(&self, _: &Invocation) -> Result<(), String> { unreachable!() }
    fn findings(&self) -> Result<Vec<(String, String)>, String> { unreachable!() }
    fn prune(&self, _: &Prune) -> Result<(), String> { unreachable!() }
    fn prune_after_stop(&self, prune: &Prune) -> Result<(), String> {
        self.0.borrow_mut().push(prune.live.as_ref().map(|live| live.commits.clone()));
        self.1.clone()
    }
}

#[test]
fn prune_saved_prunes_only_with_a_live_set_and_a_usable_store() {
    let live = || Ok(Some(LiveSet { folders: [PathBuf::from("/nowhere/w1")].into(), commits: ["c1".into()].into() }));
    let stop = cjin_runner::told_to_stop("git worktree list");
    let rows: [(&str, Result<Option<LiveSet>, String>, bool, Result<(), String>, Vec<Option<Vec<String>>>); 6] = [
        ("live", live(), false, Ok(()), vec![Some(vec!["c1".into()])]),
        ("prune error is no fault", live(), false, Err("database error: disk".into()), vec![Some(vec!["c1".into()])]),
        ("store already unusable", live(), true, Ok(()), vec![]),
        ("git named no live set", Ok(None), false, Ok(()), vec![]),
        ("git failed", Err("git: not a repository".into()), false, Ok(()), vec![]),
        ("stopped while asking git", Err(stop), false, Ok(()), vec![]),
    ];
    for (case, answer, unusable, pruned, expected) in rows {
        let call = StoreCall::saying(CallKind::RunsTests, |_| {});
        if unusable { call.missing("4:locked"); }
        let db = Pruning(RefCell::new(Vec::new()), pruned);
        let config = JinConfig::default();
        let repo = Repo(answer);
        prune_saved(&PruneContext { top: Path::new("/nowhere/top"), config: &config, repo: &repo, runners: &NoRunners }, &db, &call);
        assert_eq!(db.0.into_inner(), expected, "{case}");
    }
}
