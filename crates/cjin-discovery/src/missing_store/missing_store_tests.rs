use super::MissingStore;
use cjin_store::*;
use cjin_rows::Row;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use store_memory::Memory;

macro_rules! digest_rows {
    ($($name:ident: $limit:expr, |$inner:ident, $store:ident, $save:ident| $body:block)*) => {$(
        #[test]
        fn $name() {
            let $inner = Memory::default().with_deadline(Deadline::new($limit));
            let $store = MissingStore::new(&$inner);
            let $save = || {
                let receipt = Receipt::new("core".into(), "zut".into(), "code".into(),
                    Default::default(), Default::default(), vec![], vec![]).unwrap();
                $store.save_receipt_with_config(&receipt, &CallerEnv::new(), "digest-a")
            };
            $body
        }
    )*};
}

digest_rows! {
    digest_round_trip: Deadline::DEFAULT, |memory, store,save| {
        assert_eq!(store.config_digest_of_receipt(&save().unwrap()), Ok(Some("digest-a".into())));
    }
    digest_save_unusable: Duration::ZERO, |memory, store,save| {
        assert!(memory.receipt("probe").is_err());
        assert_eq!(save(), Ok(String::new()));
        assert!(store.unusable());
    }
    digest_read_unusable: Duration::ZERO, |memory, store,_save| {
        assert_eq!(store.config_digest_of_receipt("id"), Ok(None));
        assert!(store.unusable());
    }
}

#[test]
fn first_commit_unusable_marks_the_store() {
    let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    let store = MissingStore::new(&memory);
    let error = store.first_commit().unwrap_err();
    assert!(Unusable::of(&error).is_some(), "{error}");
    assert!(store.unusable());
    assert!(store.read_budget_passed());
    let mut calls = 0;
    assert_eq!(store.read(|_| { calls += 1; Ok(5) }), 0);
    assert_eq!(calls, 0);
    let again = store.first_commit().unwrap_err();
    assert_eq!(Unusable::of(&again).map(|problem| problem.reason), store.unusable_reason());
}

pub(super) enum FirstCommitAnswer {
    Value(FirstCommit),
    Failure(String),
}

impl From<&str> for FirstCommitAnswer {
    fn from(error: &str) -> Self { Self::Failure(error.into()) }
}

pub(super) struct FirstCommitFailure(pub(super) FirstCommitAnswer);

macro_rules! unused_methods {
    ($(fn $name:ident(&self $(, $arg:ident: $arg_type:ty)*) -> $result:ty;)*) => {
        $(fn $name(&self $(, $arg: $arg_type)*) -> $result { unreachable!() })*
    };
}

impl Store for FirstCommitFailure {
    fn set_aside(&self) -> Option<SetAside> { None }
    fn first_commit(&self) -> Result<FirstCommit, String> {
        match &self.0 {
            FirstCommitAnswer::Value(value) => Ok(value.clone()),
            FirstCommitAnswer::Failure(error) => Err(error.clone()),
        }
    }
}

impl Receipts for FirstCommitFailure {
    unused_methods! {
        fn save_receipt(&self, _receipt: &Receipt) -> Result<String, String>;
        fn receipt(&self, _id: &str) -> Result<Option<Receipt>, String>;
        fn receipt_for(&self, _node: &str, _level: &str, _code: &str) -> Result<Option<Receipt>, String>;
        fn latest_receipt(&self, _node: &str, _level: &str) -> Result<Option<Receipt>, String>;
        fn save_receipt_with_caller_env(&self, _receipt: &Receipt, _env: &CallerEnv) -> Result<String, String>;
        fn caller_env_of_receipt(&self, _id: &str) -> Result<Option<CallerEnv>, String>;
        fn save_receipt_with_config(&self, _receipt: &Receipt, _env: &CallerEnv, _digest: &str) -> Result<String, String>;
        fn config_digest_of_receipt(&self, _id: &str) -> Result<Option<String>, String>;
    }
}

impl BuildReads for FirstCommitFailure {
    unused_methods! {
        fn programs(&self, _test: &str) -> Result<BTreeSet<String>, String>;
        fn learn_program(&self, _test: &str, _program: &str) -> Result<(), String>;
        fn build_reads(&self, _unit: &str, _artifact: &str) -> Result<Option<Vec<Row>>, String>;
        fn save_build_reads(&self, _unit: &str, _artifact: &str, _rows: &[Row]) -> Result<(), String>;
        fn build_writes(&self, _unit: &str) -> Result<Option<Vec<String>>, String>;
        fn save_build_writes(&self, _unit: &str, _files: &[String]) -> Result<(), String>;
    }
}

impl Observations for FirstCommitFailure {
    unused_methods! {
        fn observations_of(&self, _tests: &[String]) -> Result<HashMap<(String, String), Vec<Recorded>>, String>;
        fn unsettled_among(&self, _prefixes: &[String]) -> Result<BTreeSet<String>, String>;
        fn output_for(&self, _id: &str) -> Result<Option<String>, String>;
        fn observation_of(&self, _id: &str) -> Result<Option<StoredObservation>, String>;
        fn save_runs(&self, _runs: &[SavedRun], _files: &[FileTime<'_>]) -> Result<Vec<String>, String>;
        fn save_runs_made_with(&self, _runs: &[SavedRun], _runner: &str, _root: &str, _tools: &[(String, String)], _files: &[FileTime<'_>]) -> Result<Vec<String>, String>;
        fn save_runs_replacing(&self, _runs: &[SavedRun], _runner: &str, _root: &str, _tools: &[(String, String)], _replaced: &[(String, Vec<String>)], _kept: &[String], _files: &[FileTime<'_>]) -> Result<Vec<String>, String>;
        fn forget_test(&self, _test: &str, _keys: &[String], _because: Option<&str>) -> Result<usize, String>;
        fn clear_tests(&self, _tests: &[String]) -> Result<usize, String>;
    }
}

impl RegistrationIndex for FirstCommitFailure {
    unused_methods! {
        fn registrations_of(&self, _tests: &[String]) -> Result<Registrations, String>;
        fn rows_of(&self, _test: &str, _key: &str) -> Result<Vec<Row>, String>;
        fn file_times_of(&self, _files: &[(String, String)]) -> Result<HashMap<(String, String), i64>, String>;
    }
}

impl Paths for FirstCommitFailure {
    unused_methods! {
        fn groups_of(&self, _wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String>;
        fn tests_for_paths(&self, _name: &str, _hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String>;
        fn readers(&self, _kind: &str, _name: &str) -> Result<BTreeSet<(String, String)>, String>;
        fn built_from(&self, _kind: &str, _name: &str, _hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String>;
    }
}

impl Inventories for FirstCommitFailure {
    unused_methods! {
        fn inventories_of(&self, _source: &str) -> Result<Vec<StoredInventory>, String>;
        fn save_inventory_needing(&self, _source: &str, _key: &str, _rows: &[Row], _tests: &[String], _ignored: &[String],
            _needs: Option<&BTreeMap<String, String>>, _test_files: &[(String, String)]) -> Result<(), String>;
        fn save_failed_inventory(&self, _source: &str, _key: &str, _rows: &[Row], _failure: &str) -> Result<(), String>;
    }
}

impl History for FirstCommitFailure {
    fn read_budget_passed(&self) -> bool { false }
    fn unread_calls(&self) -> Vec<Unread> {
        vec![
            Unread { kind: UnreadKind::CallRecord, name: "call 7".into(), reason: "unreadable started_ms".into() },
            Unread { kind: UnreadKind::Hold, name: "hold 3".into(), reason: "unknown holder kind".into() },
        ]
    }
    fn prune(&self, _: &Prune) -> Result<(), String> { Err("prune called".into()) }
    fn prune_after_stop(&self, _: &Prune) -> Result<(), String> { Err("prune_after_stop called".into()) }
    fn prune_all(&self, _: &Prune) -> Result<Pruned, String> { Err("prune_all called".into()) }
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
        fn read_window(&self, _total: Duration) -> bool;
        fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String>;
    }
}

macro_rules! first_commit_value_rows {
    ($($name:ident: $value:expr, $expected:expr;)*) => {
        $(#[test]
        fn $name() {
            let inner = FirstCommitFailure(FirstCommitAnswer::Value($value));
            let store = MissingStore::new(&inner);
            assert_eq!(store.first_commit(), Ok($expected));
            assert!(!store.unusable());
            assert_eq!(store.unusable_reason(), None);
            assert_eq!(store.first_commit(), Ok($expected));
            assert!(!store.unusable());
        })*
    };
}

first_commit_value_rows! {
    first_commit_none_passes_through: FirstCommit::None, FirstCommit::None;
    first_commit_id_passes_through: FirstCommit::Id("abc123".into()), FirstCommit::Id("abc123".into());
    first_commit_unreadable_passes_through_without_latching: FirstCommit::Unreadable("damaged row".into()), FirstCommit::Unreadable("damaged row".into());
}

macro_rules! first_commit_rows {
    ($($name:ident: $error:literal, $reason:literal, $said:literal;)*) => {
        $(#[test]
        fn $name() {
            let inner = FirstCommitFailure($error.into());
            let store = MissingStore::new(&inner);
            assert!(store.first_commit().is_err());
            assert!(store.unusable());
            assert_eq!(store.unusable_reason().as_deref(), Some($reason));
            assert_eq!(store.said().as_deref(), Some($said));
            assert_eq!(Unusable::of(&store.first_commit().unwrap_err()).map(|problem| problem.reason), Some($reason.into()));
        })*
    };
}

first_commit_rows! {
    first_commit_plain_error_marks_store_unusable: "disk I/O error", "disk I/O error", "store unusable for this call: disk I/O error";
    first_commit_unusable_error_marks_store_unusable: "store unusable for this call: deadline", "deadline", "store unusable for this call: deadline";
}

#[test]
fn unread_calls() {
    let listed = vec![
        Unread { kind: UnreadKind::CallRecord, name: "call 7".into(), reason: "unreadable started_ms".into() },
        Unread { kind: UnreadKind::Hold, name: "hold 3".into(), reason: "unknown holder kind".into() },
    ];
    for (case, latched, reason) in [("ready", false, None), ("latched", true, Some("offline"))] {
        let inner = FirstCommitFailure("unused".into());
        let store = MissingStore::new(&inner);
        if latched { store.read::<()>(|_| Err(Unusable::new("offline").to_string())); }
        assert_eq!(store.unread_calls(), listed, "{case}");
        assert_eq!(store.unusable(), reason.is_some(), "{case}");
        assert_eq!(store.unusable_reason().as_deref(), reason, "{case}");
    }
}

#[test]
fn unusable_at_keeps_the_first_read_failure() {
    let memory = Memory::default();
    let seconds = AtomicU64::new(0);
    let clock = || Duration::from_secs(seconds.load(Ordering::Relaxed));
    let store = MissingStore::on_clock(&memory, &clock);
    store.read(|_| Ok(()));
    assert_eq!(store.unusable_at(), None);
    store.read::<()>(|_| {
        seconds.store(7, Ordering::Relaxed);
        store.read::<()>(|_| Err(Unusable::new("deadline").into()));
        assert_eq!(store.unusable_at(), Some(Duration::from_secs(7)));
        seconds.store(9, Ordering::Relaxed);
        Err(Unusable::new("offline").into())
    });
    assert_eq!(store.unusable_at(), Some(Duration::from_secs(7)));
    assert_eq!(store.unusable_reason().as_deref(), Some("deadline"));
}

#[test]
fn unusable_without_a_clock_has_no_moment() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    store.read::<()>(|_| Err(Unusable::new("deadline").into()));
    assert!(store.unusable());
    assert_eq!(store.unusable_at(), None);
}

#[test]
fn unusable_reason_latches_on_read() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    assert_eq!(store.unusable_reason(), None);
    store.read::<()>(|_| Err(format!("lookup: {}", Unusable::new("deadline"))));
    assert_eq!(store.unusable_reason().as_deref(), Some("deadline"));
}

macro_rules! refusal_rows {
    ($($name:ident: $error:expr;)+) => {
        $(#[test]
        fn $name() {
            let memory = Memory::default();
            let store = MissingStore::new(&memory);
            let expected = "4:a write reached a store Jin opened read-only and the store refused it (save_pending).\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
            assert_eq!(store.write(2, |_| Err($error)), Err(expected.to_string()));
            let mut writes = 0;
            assert_eq!(store.write(4, |_| { writes += 1; Ok(6) }), Ok(4));
            assert_eq!(writes, 0);
            let mut reads = 0;
            assert_eq!(store.read(|_| { reads += 1; Ok(5) }), 5);
            assert_eq!(reads, 1);
            assert!(!store.unusable());
            assert_eq!(store.unusable_reason(), None);
            assert_eq!(store.said(), None);
        })+
    };
}

refusal_rows! {
    raw_refusal_latches_writes: ReadOnlyRefusal::new("save_pending").into();
    nested_refusal_latches_writes: "4:a write reached a store Jin opened read-only and the store refused it (save_pending).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into();
}

#[test]
fn read_write_and_report_by_store_state() {
    let tagged = || format!("lookup: {}", Unusable::new("deadline"));
    for (read, write, value, saved, reason, stopped) in [
        (Ok(3), Ok(7), 3, Ok(7), None, false),
        (Err("row 9".into()), Ok(7), 0, Ok(2), Some("store unusable for this call: row 9"), true),
        (Err("4:row 9".into()), Ok(7), 0, Ok(2), Some("store unusable for this call: row 9"), true),
        (Err(tagged()), Ok(7), 0, Ok(2), Some("store unusable for this call: deadline"), true),
        (Ok(3), Err("4:disk full".into()), 3, Ok(2), Some("store unusable for this call: disk full"), true),
        (Ok(3), Err("refused".into()), 3, Ok(2), Some("refused"), true),
        (Ok(3), Err("refused: conflict".into()), 3, Err("refused: conflict".into()), None, false),
        (Ok(3), Err(ReadOnlyRefusal::new("save_pending").into()), 3,
            Err("4:a write reached a store Jin opened read-only and the store refused it (save_pending).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into()), None, false),
        (Ok(3), Err("4:a write reached a store Jin opened read-only and the store refused it (save_feedback).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into()), 3,
            Err("4:a write reached a store Jin opened read-only and the store refused it (save_feedback).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into()), None, false),
        (Ok(3), Err(tagged()), 3, Ok(2), Some("store unusable for this call: deadline"), true),
    ] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        assert_eq!(store.read(|_| read), value, "{reason:?}");
        assert_eq!(store.write(2, |_| write), saved, "{reason:?}");
        assert_eq!(store.unusable(), stopped, "{reason:?}");
        match reason {
            Some(token) => assert!(store.said().unwrap().contains(token), "{token}"),
            None => assert_eq!(store.said(), None),
        }
        if stopped {
            let mut calls = 0;
            assert_eq!(store.read(|_| { calls += 1; Ok(5) }), 0);
            assert_eq!(store.write(4, |_| { calls += 1; Ok(6) }), Ok(4));
            assert_eq!(calls, 0);
        } else {
            assert_eq!(store.unusable_reason(), None);
            assert_eq!(store.read(|_| Ok(5)), 5);
        }
    }
}
