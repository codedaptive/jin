// codechi:test zit
#[allow(dead_code)]
mod support;

use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, GROUP, WT};
use cjin_store::{BuildReads, CallerEnv, CallerEnvValue::Digest, Finding, History, Inventories, Invocation, Live, Newest, Observations, OpenError, Paths, Prune, ReadOnlyRefusal, Receipts, RegistrationIndex, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::{types::Value, Connection, OpenFlags};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use support::{run, to_older};

fn content(path: &Path) -> BTreeMap<String, (Option<String>, Vec<String>)> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let tables: Vec<(String, Option<String>)> = db.prepare(
        "SELECT name, sql FROM sqlite_master WHERE type='table' ORDER BY name"
    ).unwrap().query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
    tables.into_iter().map(|(name, schema)| {
        let quoted = name.replace('"', "\"\"");
        let mut statement = db.prepare(&format!("SELECT * FROM \"{quoted}\"")).unwrap();
        let columns = statement.column_count();
        let mut rows: Vec<String> = statement.query_map([], |row| {
            let values: Result<Vec<Value>, _> = (0..columns).map(|i| row.get(i)).collect();
            Ok(format!("{:?}", values?))
        }).unwrap().map(Result::unwrap).collect();
        rows.sort();
        (name, (schema, rows))
    }).collect()
}

fn listing(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| !name.ends_with("-wal") && !name.ends_with("-shm")).collect()
}

#[test]
fn read_only_reads_preserve_existing_store() {
    let dir = tempfile::tempdir().unwrap();
    let path = store_path(dir.path(), "proof");
    let wal = path.with_file_name(format!("{}-wal", path.file_name().unwrap().to_string_lossy()));
    let journal = path.with_file_name(format!("{}-journal", path.file_name().unwrap().to_string_lossy()));
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let rows = [Row::new(WT, "x", "h"), Row::new(GROUP, "g", "v")];
    let members = [Row::new(WT, "y", "h")];
    let ids = db.save_runs(&[
        SavedRun { group: Some(("g", "v", &members)), ..run("k", "pass", &rows) },
        SavedRun { test: "b", ..run("failed", "fail", &[Row::new(WT, "bad", "h")]) },
    ]).unwrap();
    let receipt = Receipt::new("repo".into(), "zut".into(), "h".into(),
        [("a.rs".to_string(), "h".to_string())].into(), [("/data/x".to_string(), "9".to_string())].into(),
        vec![HeldTest { test: "a".into(), result: ids[0].clone(), outcome: "pass".into() }], vec![]).unwrap();
    let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
    let receipt_id = db.save_receipt_with_config(&receipt, &env, "cfg1").unwrap();
    db.save_pending("a", "pending", &rows).unwrap();
    db.save_findings(&[Finding::Feedback { kind: "slow", tests: &["a".into()], message: "feedback".into() }]).unwrap();
    db.save_finding("error", "a", &[], "finding").unwrap();
    db.save_invocation(&Invocation { caller: "c", kind: "prove", reason: "", picked: 2, answered: 0, ran: 2, refused: 0, seconds: 1 }).unwrap();
    let call_id = db.start_call(101, 1001).unwrap();
    db.save_inventory("source", "inventory", &rows, &["a".into()], &[]).unwrap();
    db.learn_program("a", "program").unwrap();
    db.save_build_reads("unit", "artifact", &members).unwrap();
    drop(db);
    assert!(std::fs::metadata(&journal).map_or(true, |m| m.len() == 0), "hot journal: {journal:?}");
    let before_content = content(&path);
    let before_listing = listing(dir.path());
    let before_bytes = std::fs::read(&path).unwrap();
    let before_wal = std::fs::read(&wal).ok();
    let db = open_store(dir.path(), "proof", ReadOnly).unwrap();
    let mut failed = Vec::new();
    macro_rules! check {
        ($name:literal, $actual:expr, $expected:expr) => {{
            let actual = $actual;
            let expected = $expected;
            if actual != Ok(expected.clone()) { failed.push(format!("{}: actual {actual:?}, expected {expected:?}", $name)); }
        }};
    }
    check!("observations_of", db.observations_of(&["a".into()]).map(|v| v.get(&("a".into(), "k".into())).cloned()),
        Some(vec![cjin_store::Observation { id: ids[0].clone(), outcome: "pass".into() }]));
    check!("unsettled_among", db.unsettled_among(&["b".into()]), BTreeSet::from(["b".into()]));
    check!("output_for", db.output_for(&ids[0]), Some("log".into()));
    check!("observation_of", db.observation_of(&ids[0]).map(|v| v.map(|o| (o.id, o.test, o.key))), Some((ids[0].clone(), "a".into(), "k".into())));
    check!("receipt", db.receipt(&receipt_id).map(|v| v.map(|r| r.id())), Some(receipt_id.clone()));
    check!("receipt_for", db.receipt_for("repo", "zut", "h").map(|v| v.map(|r| r.id())), Some(receipt_id.clone()));
    check!("latest_receipt", db.latest_receipt("repo", "zut").map(|v| v.map(|r| r.id())), Some(receipt_id.clone()));
    check!("latest_states", db.latest_states("repo", "zut").map(|v| v.map(|s| s.files)), Some([("a.rs".to_string(), "h".to_string())].into()));
    check!("caller_env_of_receipt", db.caller_env_of_receipt(&receipt_id), Some(env));
    check!("config_digest_of_receipt", db.config_digest_of_receipt(&receipt_id), Some("cfg1".into()));
    check!("pending_of", db.pending_of(&["a".into()]).map(|v| v.get("a").map(|p| p.0.clone())), Some("pending".into()));
    check!("findings", db.findings().map(|v| v.contains(&("error".into(), "finding".into()))), true);
    check!("unclosed_calls", db.unclosed_calls().map(|v| v.into_iter().map(|c| (c.id, c.pid, c.started_ms)).collect::<Vec<_>>()), vec![(call_id, 101, 1001)]);
    check!("registrations_of", db.registrations_of(&["a".into()]).map(|v| (v.by_test.get("a").map(|keys| keys.keys().cloned().collect::<Vec<_>>()), v.duration_ms.get("a").copied())), (Some(vec!["k".to_string()]), Some(42)));
    check!("latest_keys", db.latest_keys(&["a".into()]).map(|v| v.get("a").cloned()), Some(Newest::Usable("k".into())));
    check!("rows_of", db.rows_of("a", "k"), rows.to_vec());
    check!("groups_of", db.groups_of(&[("g".into(), "v".into())]).map(|v| v.get(&("g".into(), "v".into())).cloned()), Some(members.to_vec()));
    let readers = BTreeSet::from([("a".to_string(), "k".to_string())]);
    check!("tests_for_paths", db.tests_for_paths("y", Some("h")), readers.clone());
    check!("readers", db.readers(WT, "x"), readers.clone());
    check!("built_from", db.built_from(WT, "x", Some("h")), readers);
    check!("inventories_of", db.inventories_of("source").map(|v| v.into_iter().map(|i| (i.key, i.rows, i.tests, i.ignored, i.needs_features)).collect::<Vec<_>>()),
        vec![("inventory".to_string(), rows.to_vec(), vec!["a".to_string()], Vec::<String>::new(), None::<Vec<String>>)]);
    check!("programs", db.programs("a"), BTreeSet::from(["program".into()]));
    check!("build_reads", db.build_reads("unit", "artifact"), Some(members.to_vec()));
    drop(db);
    let after_content = content(&path);
    for name in before_content.keys().chain(after_content.keys()).collect::<BTreeSet<_>>() {
        if before_content.get(name) != after_content.get(name) {
            failed.push(format!("table {name}: before {:?}, after {:?}", before_content.get(name), after_content.get(name)));
        }
    }
    let after_listing = listing(dir.path());
    if before_listing != after_listing { failed.push(format!("listing: before {before_listing:?}, after {after_listing:?}")); }
    let after_bytes = std::fs::read(&path).unwrap();
    if before_bytes != after_bytes {
        let differences: Vec<_> = before_bytes.iter().zip(&after_bytes).enumerate().filter(|(_, (a, b))| a != b).take(20)
            .map(|(i, (a, b))| (i, *a, *b)).collect();
        failed.push(format!("main bytes: lengths {} -> {}, first differences {differences:?}", before_bytes.len(), after_bytes.len()));
    }
    let after_wal = std::fs::read(&wal).ok();
    if after_wal.as_ref().is_some_and(|v| !v.is_empty()) && after_wal != before_wal {
        failed.push(format!("wal changed: before length {:?}, after length {:?}", before_wal.as_ref().map(Vec::len), after_wal.as_ref().map(Vec::len)));
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn read_only_writes_are_refused_and_change_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = store_path(dir.path(), "proof");
    let journal = path.with_file_name(format!("{}-journal", path.file_name().unwrap().to_string_lossy()));
    let rows = [Row::new(WT, "x", "h")];
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let ids = db.save_runs(&[run("k", "pass", &rows), SavedRun { test: "b", ..run("other", "pass", &rows) }]).unwrap();
    let receipt = Receipt::new("repo".into(), "zut".into(), "h".into(),
        [("a.rs".to_string(), "h".to_string())].into(), BTreeMap::new(),
        vec![HeldTest { test: "a".into(), result: ids[0].clone(), outcome: "pass".into() }], vec![]).unwrap();
    let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
    let receipt_id = db.save_receipt_with_config(&receipt, &env, "cfg1").unwrap();
    db.save_pending("a", "pending", &rows).unwrap();
    db.save_pending("b", "pending", &rows).unwrap();
    db.learn_program("a", "program").unwrap();
    let call_id = db.start_call(101, 1001).unwrap();
    drop(db);

    let db = open_store(dir.path(), "proof", ReadOnly).unwrap();
    let before_content = content(&path);
    let before_bytes = std::fs::read(&path).unwrap();
    let before_listing = listing(dir.path());
    let mut failed = Vec::new();
    let faults = [("b".to_string(), "fault".to_string())].into();
    let findings = [Finding::Feedback { kind: "slow", tests: &["b".into()], message: "feedback".into() }];
    let invocation = Invocation { caller: "c", kind: "prove", reason: "", picked: 2, answered: 0, ran: 2, refused: 0, seconds: 1 };
    let prune = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    let cases = [
        ("save_runs", db.save_runs(&[run("new", "pass", &rows)]).map(|_| ())),
        ("forget_test", db.forget_test("b", &["other".into()], None).map(|_| ())),
        ("forget_passes", db.forget_passes(&[("a".into(), vec!["k".into()])]).map(|_| ())),
        ("save_receipt", db.save_receipt(&receipt).map(|_| ())),
        ("save_receipt_with_config", db.save_receipt_with_config(&receipt, &env, "cfg2").map(|_| ())),
        ("save_receipt_with_caller_env", db.save_receipt_with_caller_env(&receipt, &env).map(|_| ())),
        ("save_pending", db.save_pending("b", "changed", &rows)),
        ("clear_pending", db.clear_pending(&["b"])),
        ("update_faults", db.update_faults(&[], &faults).map(|_| ())),
        ("save_findings", db.save_findings(&findings)),
        ("save_invocation", db.save_invocation(&invocation)),
        ("start_call", db.start_call(102, 1002).map(|_| ())),
        ("close_call", db.close_call(call_id, None)),
        ("prune", db.prune(&prune)),
        ("save_inventory", db.save_inventory("source", "inventory", &rows, &["a".into()], &[])),
        ("save_inventory_needing", db.save_inventory_needing("source", "inventory", &rows, &["a".into()], &[], None)),
        ("learn_program", db.learn_program("a", "another")),
        ("save_build_reads", db.save_build_reads("unit", "artifact", &rows)),
    ].into_iter().map(|(call, result)| (call, call, result)).chain([
        ("prune empty", "prune", db.prune(&Prune { versions: vec![], live: None })),
        ("save_runs empty", "save_runs", db.save_runs(&[]).map(|_| ())),
        ("save_runs_made_with empty", "save_runs_made_with", db.save_runs_made_with(&[], "cargo", &[]).map(|_| ())),
        ("save_runs_made_with non-empty", "save_runs_made_with", db.save_runs_made_with(&[run("new2", "pass", &rows)], "cargo", &[]).map(|_| ())),
        ("save_runs_replacing empty", "save_runs_replacing", db.save_runs_replacing(&[], &[], &[]).map(|_| ())),
        ("save_runs_replacing non-empty", "save_runs_replacing", db.save_runs_replacing(&[run("new3", "pass", &rows)], &[("a".into(), vec!["k".into()])], &[]).map(|_| ())),
        ("save_findings empty", "save_findings", db.save_findings(&[])),
        ("forget_test empty", "forget_test", db.forget_test("b", &[], None).map(|_| ())),
        ("forget_passes empty", "forget_passes", db.forget_passes(&[]).map(|_| ())),
        ("clear_pending empty", "clear_pending", db.clear_pending(&[])),
        ("update_faults empty", "update_faults", db.update_faults(&[], &BTreeMap::new()).map(|_| ())),
        ("save_pending empty inputs", "save_pending", db.save_pending("b", "changed", &[])),
        ("save_build_reads empty rows", "save_build_reads", db.save_build_reads("unit", "artifact", &[])),
        ("save_inventory empty lists", "save_inventory", db.save_inventory("source", "inventory", &[], &[], &[])),
        ("save_run", "save_run", db.save_run(&run("new4", "pass", &rows)).map(|_| ())),
        ("save_feedback", "save_feedback", db.save_feedback("slow", &["b".into()], "feedback")),
        ("save_finding", "save_finding", db.save_finding("error", "b", &[], "finding")),
    ]);
    for (label, call, result) in cases {
        match result {
            Err(error) if ReadOnlyRefusal::of(&error) == Some(ReadOnlyRefusal::new(call)) => (),
            other => failed.push(format!("{label}: expected read-only refusal for {call}, got {other:?}")),
        }
    }
    macro_rules! check {
        ($name:literal, $actual:expr, $expected:expr) => {{
            let actual = $actual;
            let expected = $expected;
            if actual != Ok(expected.clone()) { failed.push(format!("{}: actual {actual:?}, expected {expected:?}", $name)); }
        }};
    }
    check!("observations_of", db.observations_of(&["a".into()]).map(|v| v.get(&("a".into(), "k".into())).cloned()),
        Some(vec![cjin_store::Observation { id: ids[0].clone(), outcome: "pass".into() }]));
    check!("receipt", db.receipt(&receipt_id).map(|v| v.map(|r| r.id())), Some(receipt_id));
    check!("pending_of", db.pending_of(&["a".into()]).map(|v| v.get("a").map(|p| p.0.clone())), Some("pending".into()));
    check!("programs", db.programs("a"), BTreeSet::from(["program".into()]));
    drop(db);
    if content(&path) != before_content { failed.push("main content changed".into()); }
    if std::fs::read(&path).unwrap() != before_bytes { failed.push("main bytes changed".into()); }
    if listing(dir.path()) != before_listing { failed.push("directory listing changed".into()); }
    if std::fs::metadata(&journal).is_ok_and(|m| m.len() != 0) { failed.push("hot journal".into()); }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn read_only_legacy_writes_are_refused_and_reads_answer() {
    let mut failed = Vec::new();
    for (version, call) in [2, 3, 4].into_iter().flat_map(|version| {
        ["save_runs", "save_inventory", "save_pending"].into_iter().map(move |call| (version, call))
    }) {
        let dir = tempfile::tempdir().unwrap();
        let path = store_path(dir.path(), "proof");
        let rows = [Row::new(WT, "x", "h")];
        let db = open_store(dir.path(), "proof", Write).unwrap();
        db.save_run(&run("k", "pass", &rows)).unwrap();
        drop(db);
        to_older(dir.path(), version, call, &[]);
        let db = open_store(dir.path(), "proof", ReadOnly).unwrap();
        let before = std::fs::read(&path).unwrap();
        let result = match call {
            "save_runs" => db.save_runs(&[run("new", "pass", &rows)]).map(|_| ()),
            "save_inventory" => db.save_inventory("source", "inventory", &rows, &["a".into()], &[]),
            "save_pending" => db.save_pending("a", "pending", &rows),
            _ => unreachable!(),
        };
        match result {
            Err(error) if ReadOnlyRefusal::of(&error) == Some(ReadOnlyRefusal::new(call)) => (),
            other => failed.push(format!("version {version}, {call}: expected read-only refusal, got {other:?}")),
        }
        let actual = db.rows_of("a", "k");
        if actual != Ok(rows.to_vec()) {
            failed.push(format!("version {version}, {call}: rows_of after refusal: {actual:?}, expected {rows:?}"));
        }
        drop(db);
        if std::fs::read(&path).unwrap() != before {
            failed.push(format!("version {version}, {call}: main bytes changed"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn read_only_latched_writes_answer_the_held_fault() {
    let mut failed = Vec::new();
    for call in ["save_pending", "clear_pending", "save_runs", "prune", "save_findings", "save_inventory", "save_receipt_with_config"] {
        let dir = tempfile::tempdir().unwrap();
        drop(open_store(dir.path(), "proof", Write).unwrap());
        let db = open_store(dir.path(), "proof", ReadOnly).unwrap()
            .with_deadline(cjin_store::Deadline::new(std::time::Duration::ZERO));
        let held = db.rows_of("a", "k").unwrap_err();
        assert!(cjin_store::Unusable::of(&held).is_some(), "{call}: read did not latch: {held}");
        let result = match call {
            "save_pending" => db.save_pending("a", "pending", &[]),
            "clear_pending" => db.clear_pending(&["a"]),
            "save_runs" => db.save_runs(&[run("k", "pass", &[])]).map(|_| ()),
            "prune" => db.prune(&Prune { versions: vec![], live: None }),
            "save_findings" => db.save_findings(&[]),
            "save_inventory" => db.save_inventory("source", "inventory", &[], &[], &[]),
            "save_receipt_with_config" => {
                let receipt = Receipt::new("repo".into(), "zut".into(), "h".into(),
                    [("a.rs".to_string(), "h".to_string())].into(), BTreeMap::new(),
                    vec![HeldTest { test: "a".into(), result: "result".into(), outcome: "pass".into() }], vec![]).unwrap();
                let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
                db.save_receipt_with_config(&receipt, &env, "cfg1").map(|_| ())
            },
            _ => unreachable!(),
        };
        match result {
            Err(error) if cjin_store::Unusable::of(&error).is_some()
                && ReadOnlyRefusal::of(&error).is_none() && error == held => (),
            other => failed.push(format!("{call}: expected held fault {held:?}, got {other:?}")),
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn write_mode_latched_writes_answer_the_held_fault() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    db.save_pending("a", "original", &[]).unwrap();
    let db = db.with_deadline(cjin_store::Deadline::new(std::time::Duration::ZERO));
    let held = db.rows_of("a", "k").unwrap_err();
    assert!(db.read_budget_passed());
    assert!(cjin_store::Unusable::of(&held).is_some());
    assert!(ReadOnlyRefusal::of(&held).is_none());
    assert_eq!(db.clear_pending(&["a"]).unwrap_err(), held);
    assert_eq!(db.save_pending("a", "replacement", &[]).unwrap_err(), held);
    drop(db);
    let reopened = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert_eq!(reopened.pending_of(&["a".into()]).unwrap(), [("a".into(), ("original".into(), vec![]))].into());
}

#[test]
fn read_only_missing_store_creates_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let absent = dir.path().join("absent");
    let mut failed = Vec::new();
    for (label, folder) in [("existing folder", dir.path()), ("absent folder", absent.as_path())] {
        let result = open_store(folder, "proof", ReadOnly);
        if !matches!(result, Err(OpenError::Missing(_))) { failed.push(format!("{label}: expected Missing")); }
        if folder == absent && absent.exists() { failed.push("absent folder was created".into()); }
        let entries = listing(dir.path());
        if !entries.is_empty() { failed.push(format!("{label}: unexpected entries {entries:?}")); }
        let all: Vec<_> = std::fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
        if !all.is_empty() { failed.push(format!("{label}: folder is not empty: {all:?}")); }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}
