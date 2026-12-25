// codechi:test zut
use crate::with_call::with_call;
use cjin_store::{
    CallKind, CallStart, Faults, Finding, History, Holder, Invocation, OpenCall, PendingTests, Prune, Pruned,
};
use std::{cell::RefCell, path::Path};

struct Recorder {
    order: RefCell<Vec<&'static str>>,
    started: RefCell<Vec<CallStart>>,
    start: Result<(), String>,
    close: Result<(), String>,
}

impl History for Recorder {
    fn start_call(&self, start: &CallStart) -> Result<(), String> {
        self.order.borrow_mut().push("start");
        self.started.borrow_mut().push(start.clone());
        self.start.clone()
    }
    fn close_call(&self, holder: Option<&Holder>) -> Result<(), String> {
        assert!(holder.is_none());
        self.order.borrow_mut().push("close");
        self.close.clone()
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
    fn hold_answered(&self, _: &[String], _: &[String], _: &[(String, String)]) -> Result<(), String> { unreachable!() }
    fn prune(&self, _: &Prune) -> Result<(), String> { unreachable!() }
    fn read_budget_passed(&self) -> bool { unreachable!() }
    fn read_window(&self, _: std::time::Duration) -> bool { unreachable!() }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> { unreachable!() }
}

#[test]
fn with_call_opens_before_the_body_and_closes_whatever_it_returned() {
    let folder = Path::new("/no-such-folder/with-call");
    let whole = vec!["start", "body", "close"];
    let fail = |text: &str| Err::<(), String>(text.into());
    let stop = cjin_runner::told_to_stop("git worktree list");
    let c1 = Ok(Some("c1"));
    for (name, kind, head, start, close, body, order, result, finding) in [
        ("no call", None, c1, Ok(()), Ok(()), Ok(7), vec!["body"], Ok(7), None),
        ("no call, body error", None, c1, Ok(()), Ok(()), Err("4:broken"), vec!["body"], Err("4:broken"), None),
        ("prove", Some(CallKind::Prove), c1, Ok(()), Ok(()), Ok(7), whole.clone(), Ok(7), None),
        ("init, body error", Some(CallKind::Init), c1, Ok(()), Ok(()), Err("4:broken"), whole.clone(), Err("4:broken"), None),
        ("stop", Some(CallKind::Forget), c1, Ok(()), Ok(()), Err(stop.as_str()), whole.clone(), Err(stop.as_str()), None),
        ("commit lookup fails", Some(CallKind::Forget), Err("git: broken"), Ok(()), Ok(()), Ok(7), vec![],
            Err("git: broken"), None),
        ("start fails", Some(CallKind::Forget), c1, fail("busy"), Ok(()), Ok(7), vec!["start"],
            Err("store not ready, nothing run: busy"), None),
        ("start fails with a store fault", Some(CallKind::Init), c1, fail("4:database error: lost"), Ok(()), Ok(7),
            vec!["start"], Err("store not ready, nothing run: database error: lost"), None),
        ("close fails", Some(CallKind::Forget), c1, Ok(()), fail("locked"), Ok(7), whole.clone(), Ok(7),
            Some("call not closed: locked")),
        ("body and close fail", Some(CallKind::Prove), c1, Ok(()), fail("locked"), Err("4:broken"), whole, Err("4:broken"),
            Some("call not closed: locked")),
    ] {
        let db = Recorder { order: RefCell::default(), started: RefCell::default(), start, close };
        let commit = || {
            assert!(kind.is_some(), "{name}: the commit was looked up without a call");
            head.map(|sha| sha.map(str::to_owned)).map_err(str::to_owned)
        };
        let (ended, said) = with_call(&db, kind, folder, commit, |db| {
            db.order.borrow_mut().push("body");
            body.map_err(str::to_owned)
        });
        if db.start.is_err() {
            let error = ended.unwrap_err();
            let fault = cjin_cases::ToolFault::from_text(&error).map(|fault| fault.reason);
            assert_eq!(fault.as_deref(), Some(cjin_cases::STORE_NOT_READY), "{name}");
            assert!(error.contains(result.unwrap_err()), "{name}: {error}");
        } else {
            assert_eq!(ended, result.map_err(str::to_owned), "{name}");
        }
        assert_eq!(said.as_deref(), finding, "{name}");
        assert_eq!(db.order.into_inner(), order, "{name}");
        let started = db.started.into_inner();
        assert_eq!(started.iter().map(|call| call.kind).collect::<Vec<_>>(), Vec::from_iter(kind.filter(|_| order.contains(&"start"))), "{name}");
        for call in started {
            assert_eq!(call.pid, std::process::id(), "{name}");
            assert_eq!(call.folder, folder, "{name}");
            assert_eq!(call.commit.as_deref(), Some("c1"), "{name}");
            assert!(call.started_ms > 1_700_000_000_000, "{name}: {}", call.started_ms);
        }
    }
}
