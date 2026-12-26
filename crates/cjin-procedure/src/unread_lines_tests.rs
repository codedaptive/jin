// codechi:test zut
use cjin_rows::Row;
use cjin_store::{
    CallStart, Faults, Finding, History, Holder, Invocation, OpenCall, PendingTests, Prune, Pruned,
    Unread, UnreadKind,
};
use std::time::Duration;

struct Listed(Vec<Unread>);

macro_rules! unused_methods {
    ($(fn $name:ident(&self $(, $arg:ident: $ty:ty)*) -> $ret:ty;)*) => {
        $(fn $name(&self $(, $arg: $ty)*) -> $ret { unreachable!() })*
    };
}

impl History for Listed {
    fn unread_calls(&self) -> Vec<Unread> {
        self.0.clone()
    }

    unused_methods! {
        fn pending_of(&self, _tests: &[String]) -> Result<PendingTests, String>;
        fn save_pending(&self, _test: &str, _reason: &str, _inputs: &[Row]) -> Result<(), String>;
        fn clear_pending(&self, _tests: &[&str]) -> Result<(), String>;
        fn update_faults(&self, _completed: &[&str], _faults: &Faults) -> Result<Faults, String>;
        fn save_findings(&self, _findings: &[Finding]) -> Result<(), String>;
        fn save_invocation(&self, _call: &Invocation) -> Result<(), String>;
        fn findings(&self) -> Result<Vec<(String, String)>, String>;
        fn start_call(&self, _start: &CallStart) -> Result<(), String>;
        fn close_call(&self, _holder: Option<&Holder>) -> Result<(), String>;
        fn hold_answered(&self, _results: &[String], _receipts: &[String], _listings: &[(String, String)]) -> Result<(), String>;
        fn prune(&self, _prune: &Prune) -> Result<(), String>;
        fn prune_all(&self, _prune: &Prune) -> Result<Pruned, String>;
        fn read_budget_passed(&self) -> bool;
        fn read_window(&self, _total: Duration) -> bool;
        fn prune_after_stop(&self, _prune: &Prune) -> Result<(), String>;
        fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String>;
    }
}

#[test]
fn unread_lines() {
    let record = |kind, name: &str, reason: &str| Unread { kind, name: name.into(), reason: reason.into() };
    for (name, listed, expected) in [
        (
            "a call record and a hold",
            vec![
                record(UnreadKind::CallRecord, "call 7", "unreadable started_ms"),
                record(UnreadKind::Hold, "hold 3", "unknown holder kind"),
            ],
            vec![
                "a call record Jin cannot read (unreadable started_ms); it holds nothing",
                "a hold Jin cannot read (unknown holder kind); it holds nothing",
            ],
        ),
        (
            "two records with the same reason are each named",
            vec![
                record(UnreadKind::CallRecord, "call 7", "unreadable started_ms"),
                record(UnreadKind::CallRecord, "call 8", "unreadable started_ms"),
            ],
            vec![
                "a call record Jin cannot read (unreadable started_ms); it holds nothing",
                "a call record Jin cannot read (unreadable started_ms); it holds nothing",
            ],
        ),
        ("none handed back", vec![], vec![]),
    ] {
        assert_eq!(super::unread_lines(&Listed(listed)), expected, "{name}");
    }
}
