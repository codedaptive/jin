// codechi:test zit
mod stand_ins;

use cjin_procedure::World;
use cjin_report::Report;
use cjin_rows::Row;
use cjin_store::*;
use stand_ins::Repo;
use std::collections::{BTreeMap, BTreeSet, HashMap};

struct NoStore;

macro_rules! no_call {
    ($name:ident($($arg:ident: $ty:ty),*) -> $output:ty) => {
        fn $name(&self, $($arg: $ty),*) -> $output {
            let _ = ($($arg,)*);
            panic!("store called: {}", stringify!($name))
        }
    };
}

impl Store for NoStore {
    no_call!(set_aside() -> Option<SetAside>);
    no_call!(first_commit() -> Result<FirstCommit, String>);
}

impl Receipts for NoStore {
    no_call!(receipt(id: &str) -> Result<Option<Receipt>, String>);
    no_call!(receipt_for(node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String>);
    no_call!(latest_receipt(node: &str, level: &str) -> Result<Option<Receipt>, String>);
    no_call!(save_receipt(receipt: &Receipt) -> Result<String, String>);
    no_call!(save_receipt_with_caller_env(receipt: &Receipt, env: &CallerEnv) -> Result<String, String>);
    no_call!(save_receipt_with_config(receipt: &Receipt, env: &CallerEnv, digest: &str) -> Result<String, String>);
    no_call!(caller_env_of_receipt(id: &str) -> Result<Option<CallerEnv>, String>);
    no_call!(config_digest_of_receipt(id: &str) -> Result<Option<String>, String>);
}

impl BuildReads for NoStore {
    no_call!(programs(test: &str) -> Result<BTreeSet<String>, String>);
    no_call!(build_reads(unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String>);
    no_call!(build_writes(unit: &str) -> Result<Option<Vec<String>>, String>);
    no_call!(learn_program(test: &str, program: &str) -> Result<(), String>);
    no_call!(save_build_reads(unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String>);
    no_call!(save_build_writes(unit: &str, files: &[String]) -> Result<(), String>);
}

impl Observations for NoStore {
    no_call!(observations_of(tests: &[String]) -> Result<HashMap<(String, String), Vec<Recorded>>, String>);
    no_call!(unsettled_among(prefixes: &[String]) -> Result<BTreeSet<String>, String>);
    no_call!(output_for(id: &str) -> Result<Option<String>, String>);
    no_call!(observation_of(id: &str) -> Result<Option<StoredObservation>, String>);
    no_call!(save_runs(runs: &[SavedRun], files: &[FileTime<'_>]) -> Result<Vec<String>, String>);
    no_call!(save_runs_made_with(
        runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)], files: &[FileTime<'_>]
    ) -> Result<Vec<String>, String>);
    no_call!(save_run(run: &SavedRun, files: &[FileTime<'_>]) -> Result<String, String>);
    no_call!(save_runs_replacing(
        runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String], files: &[FileTime<'_>]
    ) -> Result<Vec<String>, String>);
    no_call!(forget_test(test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String>);
    no_call!(clear_tests(tests: &[String]) -> Result<usize, String>);
}

impl RegistrationIndex for NoStore {
    no_call!(registrations_of(tests: &[String]) -> Result<Registrations, String>);
    no_call!(latest_keys(tests: &[String]) -> Result<HashMap<String, Newest>, String>);
    no_call!(rows_of(test: &str, key: &str) -> Result<Vec<Row>, String>);
    no_call!(file_times_of(files: &[(String, String)]) -> Result<HashMap<(String, String), i64>, String>);
}

impl Paths for NoStore {
    no_call!(groups_of(wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String>);
    no_call!(tests_for_paths(name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String>);
    no_call!(readers(kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String>);
    no_call!(built_from(kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String>);
}

impl Inventories for NoStore {
    no_call!(inventories_of(source: &str) -> Result<Vec<StoredInventory>, String>);
    no_call!(save_inventory_needing(
        source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>, test_files: &[(String, String)]
    ) -> Result<(), String>);
    no_call!(save_failed_inventory(source: &str, key: &str, rows: &[Row], failure: &str) -> Result<(), String>);
}

impl History for NoStore {
    no_call!(pending_of(tests: &[String]) -> Result<PendingTests, String>);
    no_call!(findings() -> Result<Vec<(String, String)>, String>);
    no_call!(unclosed_calls() -> Result<Vec<OpenCall>, String>);
    no_call!(unread_calls() -> Vec<Unread>);
    no_call!(read_budget_passed() -> bool);
    no_call!(read_window(total: std::time::Duration) -> bool);
    no_call!(save_pending(test: &str, reason: &str, inputs: &[Row]) -> Result<(), String>);
    no_call!(clear_pending(tests: &[&str]) -> Result<(), String>);
    no_call!(update_faults(completed: &[&str], faults: &Faults) -> Result<Faults, String>);
    no_call!(save_findings(findings: &[Finding]) -> Result<(), String>);
    no_call!(save_invocation(call: &Invocation) -> Result<(), String>);
    no_call!(start_call(start: &CallStart) -> Result<(), String>);
    no_call!(close_call(holder: Option<&Holder>) -> Result<(), String>);
    no_call!(hold_answered(results: &[String], receipts: &[String], listings: &[(String, String)]) -> Result<(), String>);
    no_call!(prune(request: &Prune) -> Result<(), String>);
    no_call!(prune_all(request: &Prune) -> Result<Pruned, String>);
    no_call!(prune_after_stop(request: &Prune) -> Result<(), String>);
}

#[test]
fn proven_without_a_commit_names_unproven_nodes_without_reading_store() {
    let cases: &[(&str, Option<&str>, &[&str])] = &[
        ("rit", None, &[
            "not proven: zone:a zut", "not proven: zone:a zit",
            "not proven: zone:b zut", "not proven: zone:b zit", "not proven: repo rit",
        ]),
        ("zut", Some("a"), &["not proven: zone:a zut"]),
    ];
    for &(level, zone, expected) in cases {
        let repo = Repo::new();
        let mut report = Report::default();
        let result = repo.with_world(|world| {
            let world = World { store: &NoStore, ..*world };
            cjin_procedure::proven(&world, level, zone, None, &mut report)
        });
        let text = report.text();
        assert!(result.is_ok(), "{level} {zone:?}: {result:?}\n{text}");
        assert_eq!(report.exit, 1, "{level} {zone:?}: {text}");
        let named: Vec<&str> = report.stop_line.iter().chain(&report.findings).map(String::as_str)
            .filter(|line| line.starts_with("not proven: ")).collect();
        for token in expected {
            assert!(named.iter().any(|line| line.starts_with(token)), "{level} {zone:?}: missing {token}\n{text}");
        }
        assert_eq!(named.len(), expected.len(), "{level} {zone:?}: {text}");
        assert!(!text.lines().any(|line| line.contains(" holds")), "{level} {zone:?}: {text}");
        if zone == Some("a") {
            assert!(!text.contains("not proven: zone:b"), "{text}");
        }
    }
}
