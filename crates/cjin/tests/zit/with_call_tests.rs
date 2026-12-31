// codechi:test zit
use crate::store_call::StoreCall;
use crate::with_call::with_call;
use cjin_runner::{RunFault, StopKind};
use cjin_store::{
    CallKind, CallStart, Faults, Finding, History, Holder, Invocation, OpenCall, PendingTests, Prune, Pruned, Unread,
    UnreadKind,
};
use std::{cell::RefCell, path::Path};

struct Recorder {
    order: RefCell<Vec<&'static str>>,
    started: RefCell<Vec<CallStart>>,
    start: Result<(), String>,
    close: Result<(), String>,
    unread: Vec<Unread>,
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
    fn unread_calls(&self) -> Vec<Unread> {
        self.order.borrow_mut().push("unread");
        self.unread.clone()
    }
}

#[test]
fn with_call_opens_before_the_body_and_closes_whatever_it_returned() {
    let folder = Path::new("./missing-name/with-call");
    let current = std::env::current_dir().unwrap().canonicalize().unwrap();
    let stored = plain_path::plain(&current).join("missing-name").join("with-call");
    let whole = vec!["start", "body", "close", "unread"];
    let fail = |text: &str| Err::<(), String>(text.into());
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    let stop = RunFault::Stopped(StopKind::Ended, "git worktree list was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".into());
    let c1 = || Ok(Some("c1"));
    let record = Unread { kind: UnreadKind::CallRecord, name: "2".into(), reason: "its folder cannot be read".into() };
    let hold = Unread { kind: UnreadKind::Hold, name: "3".into(), reason: "its time cannot be read".into() };
    let record_line = "a call record Jin cannot read (its folder cannot be read); it holds nothing";
    let hold_line = "a hold Jin cannot read (its time cannot be read); it holds nothing";
    let both = vec![record.clone(), hold.clone()];
    for (name, kind, head, start, close, unread, body, order, result, lines) in [
        ("no call", None, c1(), Ok(()), Ok(()), vec![hold], Ok(7), vec!["body", "unread"], Ok(7), vec![hold_line]),
        ("no call, body error", None, c1(), Ok(()), Ok(()), vec![], Err(failed("4:broken")), vec!["body", "unread"],
            Err(failed("4:broken")), vec![]),
        ("prove", Some(CallKind::Prove), c1(), Ok(()), Ok(()), both.clone(), Ok(7), whole.clone(), Ok(7),
            vec![record_line, hold_line]),
        ("init, body error", Some(CallKind::Init), c1(), Ok(()), Ok(()), vec![], Err(failed("4:broken")), whole.clone(),
            Err(failed("4:broken")), vec![]),
        ("stop", Some(CallKind::Forget), c1(), Ok(()), Ok(()), vec![], Err(stop.clone()), whole.clone(),
            Err(stop.clone()), vec![]),
        ("commit lookup fails", Some(CallKind::Forget), Err(failed("git: broken")), Ok(()), Ok(()), vec![], Ok(7),
            vec!["unread"], Err(failed("git: broken")), vec![]),
        ("start fails", Some(CallKind::Forget), c1(), fail("busy"), Ok(()), vec![record], Ok(7), vec!["start", "unread"],
            Err(failed("store not ready, nothing run: busy")), vec![record_line]),
        ("start fails with a store fault", Some(CallKind::Init), c1(), fail("4:database error: lost"), Ok(()), vec![],
            Ok(7), vec!["start", "unread"], Err(failed("store not ready, nothing run: database error: lost")), vec![]),
        ("close fails", Some(CallKind::Forget), c1(), Ok(()), fail("locked"), both, Ok(7), whole.clone(), Ok(7),
            vec!["call not closed: locked", record_line, hold_line]),
        ("body and close fail", Some(CallKind::Prove), c1(), Ok(()), fail("locked"), vec![], Err(failed("4:broken")),
            whole, Err(failed("4:broken")), vec!["call not closed: locked"]),
    ] {
        let db = Recorder { order: RefCell::default(), started: RefCell::default(), start, close, unread };
        let commit = || {
            assert!(kind.is_some(), "{name}: the commit was looked up without a call");
            head.map(|sha| sha.map(str::to_owned))
        };
        let (ended, said) = with_call(&db, &StoreCall::new(), kind, folder, commit, || {
            db.order.borrow_mut().push("body");
            body
        });
        if db.start.is_err() {
            let error = ended.unwrap_err();
            let fault = cjin_cases::ToolFault::from_text(error.message()).map(|fault| fault.reason);
            assert_eq!(fault.as_deref(), Some(cjin_cases::STORE_NOT_READY), "{name}");
            assert!(error.message().contains(result.unwrap_err().message()), "{name}: {error:?}");
        } else {
            assert_eq!(ended, result, "{name}");
        }
        assert_eq!(said, lines, "{name}");
        assert_eq!(db.order.into_inner(), order, "{name}");
        let started = db.started.into_inner();
        assert_eq!(started.iter().map(|call| call.kind).collect::<Vec<_>>(), Vec::from_iter(kind.filter(|_| order.contains(&"start"))), "{name}");
        for call in started {
            assert_eq!(call.pid, std::process::id(), "{name}");
            assert_eq!(call.folder, stored, "{name}");
            assert_eq!(call.commit.as_deref(), Some("c1"), "{name}");
            assert!(call.started_ms > 1_700_000_000_000, "{name}: {}", call.started_ms);
        }
    }
}

#[cfg(unix)]
#[test]
fn with_call_records_canonical_folder_through_symlink_with_missing_suffix() {
    let temp = tempfile::tempdir().unwrap();
    let real = temp.path().join("real");
    let link = temp.path().join("link");
    std::fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let folder = link.join("missing/with-call");
    let expected = plain_path::plain(&real.canonicalize().unwrap()).join("missing/with-call");
    let db = Recorder {
        order: RefCell::default(), started: RefCell::default(), start: Ok(()), close: Ok(()), unread: vec![],
    };
    let (result, lines) = with_call(&db, &StoreCall::new(), Some(CallKind::Prove), &folder, || Ok(None), || Ok(()));
    assert_eq!(result, Ok(()));
    assert!(lines.is_empty());
    let started = db.started.borrow();
    assert_eq!(started.len(), 1);
    assert_eq!(started[0].folder, expected);
    assert_ne!(started[0].folder, plain_path::plain(&folder));
}
