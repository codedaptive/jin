// codechi:test zut
use crate::{prune_saved::prune_saved, store_call::StoreCall};
use cjin_cases::prune_not_done;
use cjin_procedure::{PruneContext, PruneCut, Runners};
use cjin_repo::{CommitAnswer, FileStates, Files, LiveSet, Repository};
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use cjin_store::{CallStart, Faults, Finding, History, Holder, Invocation, Live, OpenCall, PendingTests, Prune, Pruned};
use std::{cell::RefCell, path::Path};

struct Repo(Result<Option<LiveSet>, RunFault>);

impl Repository for Repo {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> { Ok(None) }
    fn live_set(&self, _: &Path) -> Result<Option<LiveSet>, RunFault> { self.0.clone() }
    fn files(&self, _: &Path) -> Result<Files, RunFault> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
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
    fn start_call(&self, _: &CallStart) -> Result<(), String> { unreachable!() }
    fn close_call(&self, _: Option<&Holder>) -> Result<(), String> { unreachable!() }
    fn hold_answered(&self, _: &[String], _: &[String], _: &[(String, String)]) -> Result<(), String> { unreachable!() }
    fn read_budget_passed(&self) -> bool { unreachable!() }
    fn read_window(&self, _: std::time::Duration) -> bool { unreachable!() }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> { unreachable!() }
    fn unread_calls(&self) -> Vec<cjin_store::Unread> { Vec::new() }
}

#[test]
fn prune_saved_prunes_only_with_a_live_set_and_a_usable_store() {
    let top = Path::new("");
    let live = Ok(Some(LiveSet { folders: [top.into()].into(), commits: ["tip".into()].into() }));
    let once = vec![Some(Live { folders: vec![top.into()], commits: vec!["tip".into()] })];
    let stop = RunFault::Stopped(StopKind::Ended, "git worktree list was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".into());
    let bound = RunFault::Stopped(StopKind::Bound, "git worktree list was stopped at the bound --within gave this invocation after 20.0 s".into());
    let marked = prune_not_done("REASON");
    let opening = marked.split("REASON").next().unwrap();
    for (name, answer, missing, result, said, expected, findings, ended) in [
        ("live", live.clone(), false, Ok(()), vec![], once.clone(), vec![], Ok(())),
        ("prune error", live.clone(), false, Err("locked".into()), vec![], once.clone(), vec![prune_not_done("locked")], Ok(())),
        ("already said", live.clone(), false, Err("locked".into()), vec![prune_not_done("slow store")], once,
            vec![prune_not_done("slow store")], Ok(())),
        ("unusable", live, true, Ok(()), vec![], vec![], vec![], Ok(())),
        ("no answer", Ok(None), false, Ok(()), vec![], vec![], vec![], Ok(())),
        ("git error", Err(RunFault::Failed("git: unavailable".into())), false, Ok(()), vec![], vec![], vec![], Ok(())),
        ("stop", Err(stop), false, Ok(()), vec![], vec![], vec![], Err(PruneCut::Told)),
        ("bound", Err(bound), false, Ok(()), vec![], vec![], vec![], Err(PruneCut::Bound)),
    ] {
        let call = StoreCall::saying(|_| {});
        if missing {
            call.missing("4:locked");
        }
        let db = Recorder { calls: RefCell::default(), result };
        let mut report = Report { findings: said, ..Report::default() };
        let context = PruneContext { top, config: &Default::default(), repo: &Repo(answer), runners: &Unused };
        assert_eq!(prune_saved(&context, &db, &call, &mut report), ended, "{name}");
        assert_eq!(db.calls.into_inner(), expected, "{name}");
        assert_eq!(call.unusable(), missing, "{name}");
        assert_eq!(report.findings, findings, "{name}");
        let (text, json) = (report.text(), report.json());
        for line in &findings {
            assert_eq!(text.matches(line.as_str()).count(), 1, "{name}: {text}");
            assert_eq!(json.matches(line.as_str()).count(), 1, "{name}: {json}");
        }
        let json: serde_json::Value = serde_json::from_str(&json).unwrap();
        let listed = json["findings"].as_array().unwrap().iter().filter(|f| f.as_str().unwrap().starts_with(opening)).count();
        assert_eq!(listed, findings.len(), "{name}");
    }
}
