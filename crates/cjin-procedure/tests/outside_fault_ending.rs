// codechi:test zit
mod stand_ins;

use cjin_cases::ToolFault;
use cjin_procedure::{Ask, World};
use cjin_report::Report;
use cjin_runner::RunFault;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

struct Faulted<'a> {
    rows: &'a (dyn RowSource + Sync),
    fault: Option<String>,
    may_ask: bool,
}

impl RowSource for Faulted<'_> {
    fn top(&self) -> &Path { self.rows.top() }
    fn private(&self, path: &Path) -> bool { self.rows.private(path) }
    fn is_output(&self, path: &Path, created: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>) -> bool {
        self.rows.is_output(path, created, tracked)
    }
    fn absent_untracked(&self, tracked: &BTreeSet<String>, path: &Path) -> bool {
        self.rows.absent_untracked(tracked, path)
    }
    fn declared_outside(&self, path: &Path) -> bool { self.rows.declared_outside(path) }
    fn forget(&self) { self.rows.forget() }
    fn walk_outside_again(&self) { self.rows.walk_outside_again() }
    fn outside_files(&self) -> Vec<String> { self.rows.outside_files() }
    fn outside_fault(&self) -> Option<String> {
        assert!(self.may_ask, "forget asked for outside paths with nothing stored");
        self.fault.clone()
    }
    fn passed_over(&self, rel: &str) -> bool { self.rows.passed_over(rel) }
    fn now(&self, kind: &str, name: &str) -> Row { self.rows.now(kind, name) }
    fn checked_now(&self, kind: &str, name: &str) -> String { self.rows.checked_now(kind, name) }
    fn current(&self, row: &Row) -> String { self.rows.current(row) }
    fn list_rows(&self, root: &str) -> Vec<Row> { self.rows.list_rows(root) }
    fn rows_from_reads(
        &self, reads: &BTreeSet<PathBuf>, kinds: &BTreeMap<PathBuf, &'static str>,
        failed_reads: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>, created: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        self.rows.rows_from_reads(reads, kinds, failed_reads, tracked, created)
    }
    fn changed_since(&self, rows: &[Row], started: SystemTime, evidence: Option<&RunEvidence>) -> Option<String> {
        self.rows.changed_since(rows, started, evidence)
    }
}

enum Check { FirstProve, StoredProve, Proven, StoredForget, EmptyForget }

fn outside_fault_ending(check: Check, has_fault: bool) {
    let mut repo = stand_ins::Repo::new();
    let stored = matches!(check, Check::StoredProve | Check::Proven | Check::StoredForget);
    if stored {
        let (first, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert_eq!(first.exit, 0, "{}", first.text());
        repo.started_cases.lock().unwrap().clear();
    } else {
        repo.cargo_roots.clear();
        repo.roots = vec!["a".into()];
        repo.outcomes.retain(|id, _| id == "py:a/test_one.py::test_one");
    }
    let (fault, cause) = ToolFault::no_home("~/x");
    let text = fault.error(&cause);
    repo.with_world(|world| {
        if stored {
            assert!(world.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete);
        }
        let faulted = Faulted {
            rows: world.rows, fault: has_fault.then(|| text.clone()), may_ask: !matches!(check, Check::EmptyForget),
        };
        let world = World { rows: &faulted, ..*world };
        let mut report = Report::default();
        let result = match check {
            Check::FirstProve | Check::StoredProve => {
                let ask = Ask {
                    level: "zut".into(), zone: stored.then(|| "a".into()), base: "HEAD".into(),
                    commit: "HEAD".into(), full: !stored, jobs: 1, ..Default::default()
                };
                cjin_procedure::prove_on_clock(&world, &repo.store, None, &ask, &mut report, &|| Duration::from_secs(23)).1
            }
            Check::Proven => cjin_procedure::proven(&world, "zut", Some("a"), Some("HEAD"), &mut report),
            Check::StoredForget | Check::EmptyForget => {
                let keys = cjin_procedure::holding_keys(
                    world.config, world.top, world.repo, &world.repo.file_states(world.top).unwrap(),
                    world.rows, world.runners, world.store, &stand_ins::id("a/test_one.py"),
                );
                if !stored || !has_fault {
                    assert_eq!(keys.unwrap().is_empty(), !stored);
                    return;
                }
                keys.map(drop)
            }
        };
        if has_fault {
            let Err(RunFault::Failed(ending)) = result else { panic!("{result:?}: {}", report.text()) };
            assert_eq!(ending, text);
            assert_eq!(ToolFault::from_text(&ending).map(|f| f.reason).as_deref(), Some("no-home"));
            assert!(repo.started_cases.lock().unwrap().is_empty());
        } else if stored {
            result.unwrap();
            assert_eq!(report.exit, 0, "{}", report.text());
        } else if let Err(ending) = result {
            assert!(!format!("{ending:?}").contains("no-home"), "{ending:?}");
        }
    });
}

macro_rules! outside_fault_rows {
    ($($name:ident: $check:ident, $fault:expr),+ $(,)?) => {
        $(#[test] fn $name() { outside_fault_ending(Check::$check, $fault); })+
    };
}

outside_fault_rows! {
    declared_outside_fault_ends_prove: FirstProve, true,
    no_outside_fault_does_not_end_prove_as_no_home: FirstProve, false,
    outside_fault_ends_prove_with_a_receipt: StoredProve, true,
    prove_accepts_a_receipt_without_an_outside_fault: StoredProve, false,
    outside_fault_ends_proven_with_a_receipt: Proven, true,
    proven_accepts_a_receipt_without_an_outside_fault: Proven, false,
    outside_fault_ends_forget_with_stored_keys: StoredForget, true,
    forget_finds_holding_keys_without_an_outside_fault: StoredForget, false,
    forget_ignores_outside_fault_without_stored_keys: EmptyForget, true,
}
