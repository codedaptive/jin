// codechi:test zut
use crate::{prune_saved::prune_saved, store_call::StoreCall};
use cjin_procedure::{PruneContext, Runners};
use cjin_repo::{FileStates, Files, LiveSet, Repository};
use cjin_store::{Faults, Finding, History, Invocation, Live, PendingTests, Prune, Pruned};
use std::{cell::RefCell, path::Path};

struct Repo(Result<Option<LiveSet>, String>);

impl Repository for Repo {
    fn live_set(&self, _: &Path) -> Result<Option<LiveSet>, String> { self.0.clone() }
    fn files(&self, _: &Path) -> Result<Files, String> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, String> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, String> { unreachable!() }
}

struct Unused;

impl Runners for Unused {
    fn runner(&self, _: &str) -> &dyn cjin_runner::Runner { unreachable!() }
}

struct Recorder {
    calls: RefCell<Vec<Option<Live>>>,
    result: Result<(), String>,
}

impl History for Recorder {
    fn prune(&self, prune: &Prune) -> Result<(), String> {
        self.calls.borrow_mut().push(prune.live.clone());
        self.result.clone()
    }
    fn pending_of(&self, _: &[String]) -> Result<PendingTests, String> { unreachable!() }
    fn save_pending(&self, _: &str, _: &str, _: &[cjin_rows::Row]) -> Result<(), String> { unreachable!() }
    fn clear_pending(&self, _: &[&str]) -> Result<(), String> { unreachable!() }
    fn update_faults(&self, _: &[&str], _: &Faults) -> Result<Faults, String> { unreachable!() }
    fn save_findings(&self, _: &[Finding]) -> Result<(), String> { unreachable!() }
    fn save_invocation(&self, _: &Invocation) -> Result<(), String> { unreachable!() }
    fn findings(&self) -> Result<Vec<(String, String)>, String> { unreachable!() }
    fn prune_all(&self, _: &Prune) -> Result<Pruned, String> { unreachable!() }
    fn prune_after_stop(&self, _: &Prune) -> Result<(), String> { unreachable!() }
}

#[test]
fn prune_saved_prunes_only_with_a_live_set_and_a_usable_store() {
    let top = Path::new("");
    let live = Ok(Some(LiveSet { folders: [top.into()].into(), commits: ["tip".into()].into() }));
    let once = vec![Some(Live { folders: vec![top.into()], commits: vec!["tip".into()] })];
    for (name, answer, missing, result, expected) in [
        ("live", live.clone(), false, Ok(()), once.clone()),
        ("prune error", live.clone(), false, Err("locked".into()), once),
        ("unusable", live, true, Ok(()), vec![]),
        ("no answer", Ok(None), false, Ok(()), vec![]),
        ("git error", Err("git: unavailable".into()), false, Ok(()), vec![]),
        ("stop", Err(cjin_runner::told_to_stop("git worktree list")), false, Ok(()), vec![]),
    ] {
        let call = StoreCall::saying(|_| {});
        if missing {
            call.missing("4:locked");
        }
        let db = Recorder { calls: RefCell::default(), result };
        prune_saved(&PruneContext { top, config: &Default::default(), repo: &Repo(answer), runners: &Unused }, &db, &call);
        assert_eq!(db.calls.into_inner(), expected, "{name}");
        assert_eq!(call.unusable(), missing, "{name}");
    }
}
