use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Value};
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::lookup::Narrowing;
use crate::platform::current_platform;
use crate::receipt::{seal_receipt, seal_receipt_built, LogPart, RunScope, SealedReceipt, Verdict};
use crate::run::StagedRunOutput;

use super::{
    open_store, open_store_mode, publish_fixture, test_reach_receipt, PublishError, PublishLockedError, Published,
    ReceiptsMode,
};

/// The `LogPart` of `b"abc"`.
fn abc_part() -> LogPart {
    LogPart { chars: 3, hash: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into() }
}

/// A receipt of check `unit` on linux, as `test_receipt` makes it, with covered code `code` (its key's code).
fn of_code(started_ms: u64, code: &str, names: &[&str]) -> (SealedReceipt, Vec<String>) {
    let (sealed, names) = test_receipt("unit", "linux-x86_64", started_ms, Verdict::Proven, names);
    let mut receipt = sealed.receipt;
    receipt.code.before = code.into();
    receipt.code.after = code.into();
    (seal_receipt(receipt), names)
}

#[test]
fn publish_staged_moves_the_copy_in_when_the_receipt_names_it_and_keeps_nothing_when_not() {
    // Each row: case, the receipt's log part, whether it is kept.
    let rows = [
        ("the receipt names the copy", abc_part(), true),
        ("the receipt names other bytes", LogPart::default(), false),
    ];
    for (case, log, kept) in rows {
        let repo = TempDir::new().unwrap();
        let source = TempDir::new().unwrap();
        let log_path = source.path().join("run.log");
        fs::write(&log_path, b"abc").unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let staged = store.stage_log_path(&log_path).unwrap();
        let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
        let mut receipt = sealed.receipt;
        receipt.id = String::new();
        receipt.log = log;
        let sealed = seal_receipt(receipt);

        let published = store.publish_staged(&sealed, &names, RunScope::Whole, staged, &json!({}));

        let id = &sealed.receipt.id;
        let base = repo.path().join(".jin");
        assert_eq!(fs::read_dir(base.join("tmp")).unwrap().count(), 0, "{case}");
        if kept {
            assert_eq!(published, Ok(Published { shared: true, removed: Vec::new() }), "{case}");
            assert_eq!(fs::read(base.join(format!("logs/{id}.log"))).unwrap(), b"abc", "{case}");
            assert!(base.join(format!("receipts/unit/{id}.json")).exists(), "{case}");
            continue;
        }
        assert_eq!(published, Err(PublishError::LogChanged { path: log_path.clone() }), "{case}");
        for path in [
            format!("receipts/unit/{id}.json"),
            format!("receipts/unit/{id}.scope"),
            format!("logs/{id}.log"),
            format!("results/{id}.json"),
        ] {
            assert!(!base.join(&path).exists(), "{case}: unexpected {path}");
        }
        assert!(!repo.path().join("validation/jin").exists(), "{case}");
    }
}

#[test]
fn names_that_do_not_hash_to_the_receipts_list_are_refused_and_nothing_is_written() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
    let error =
        publish_fixture(&mut store, &sealed, &["other".to_owned()], RunScope::Whole, b"", &json!({})).unwrap_err();
    // `printf 'other\n' | shasum -a 256`, first 16 hex.
    let expected =
        PublishError::ListMismatch { expected: sealed.receipt.tests.list.clone(), got: "7e4fa2eb8c7ac089".into() };
    assert_eq!(error, expected);
    assert!(!repo.path().join(".jin/receipts/unit").exists());
    assert!(!repo.path().join("validation").exists());
}

#[test]
fn a_whole_run_goes_to_the_store_and_the_directory() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Failed, &["t::a"]);
    let results = json!({"t::a": "failed"});
    let (sealed, published) =
        publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"the log", &results).unwrap();
    assert_eq!(published, Published { shared: true, removed: Vec::new() });
    let id = &sealed.receipt.id;
    let base = repo.path().join(".jin");
    assert_eq!(fs::read_to_string(base.join(format!("receipts/unit/{id}.json"))).unwrap(), sealed.text);
    assert_eq!(fs::read_to_string(base.join(format!("receipts/unit/{id}.scope"))).unwrap(), "\"whole\"");
    assert_eq!(fs::read(base.join(format!("logs/{id}.log"))).unwrap(), b"the log");
    let kept: Value = serde_json::from_slice(&fs::read(base.join(format!("results/{id}.json"))).unwrap()).unwrap();
    assert_eq!(kept, results);
    let shared = repo.path().join(format!("validation/jin/unit/{id}.json"));
    assert_eq!(fs::read_to_string(shared).unwrap(), sealed.text);
    assert_eq!(fs::read_dir(base.join("tmp")).unwrap().count(), 0);
}

#[test]
fn a_failed_scope_run_and_a_not_available_one_stay_in_the_store_and_replace_nothing() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (first, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
    let (first, _) = publish_fixture(&mut store, &first, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (partial, names) = test_receipt("unit", "linux-x86_64", 2, Verdict::Proven, &["t::a"]);
    let (unavailable, _) = test_receipt("unit", "linux-x86_64", 3, Verdict::NotAvailable, &["t::a"]);
    for (sealed, scope) in [(&partial, RunScope::Failed), (&unavailable, RunScope::Whole)] {
        let (sealed, published) = publish_fixture(&mut store, sealed, &names, scope, b"", &json!({})).unwrap();
        assert_eq!(published, Published { shared: false, removed: Vec::new() });
        let id = &sealed.receipt.id;
        assert!(!repo.path().join(format!("validation/jin/unit/{id}.json")).exists());
        assert!(repo.path().join(format!(".jin/receipts/unit/{id}.json")).exists());
    }
    assert!(repo.path().join(format!("validation/jin/unit/{}.json", first.receipt.id)).exists());
}

#[test]
fn the_next_whole_run_on_the_platform_replaces_another_keys_earlier_in_the_directory_only() {
    // Each row: case, the second run's code, whether the first (code c0de, unsigned) leaves the directory.
    let rows = [("same key", "c0de", false), ("other key", "d1ff", true)];
    for (case, code, removed) in rows {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (first, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
        let (first, _) = publish_fixture(&mut store, &first, &names, RunScope::Whole, b"", &json!({})).unwrap();
        let (second, names) = of_code(2, code, &["t::a"]);
        let (second, published) =
            publish_fixture(&mut store, &second, &names, RunScope::Whole, b"", &json!({})).unwrap();
        let expected = if removed { vec![first.receipt.id.clone()] } else { Vec::new() };
        assert_eq!(published, Published { shared: true, removed: expected }, "{case}");
        let mut seen: Vec<_> =
            store.receipts("unit").into_iter().map(|stored| (stored.receipt.id, stored.in_directory)).collect();
        seen.sort();
        let mut expected = vec![(first.receipt.id.clone(), !removed), (second.receipt.id.clone(), true)];
        expected.sort();
        assert_eq!(seen, expected, "{case}");
    }
}

#[test]
fn a_reproduce_run_stays_in_the_store_and_is_found_by_id() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (whole, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a", "t::b"]);
    let (whole, _) = publish_fixture(&mut store, &whole, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (sealed, names) = test_receipt("unit", "linux-x86_64", 2, Verdict::Proven, &["t::c"]);
    let results = json!([{"name": "t::c", "outcome": "passed"}]);
    let (sealed, published) =
        publish_fixture(&mut store, &sealed, &names, RunScope::Reproduce, b"the log", &results).unwrap();
    assert_eq!(published, Published { shared: false, removed: Vec::new() });
    let id = &sealed.receipt.id;
    let base = repo.path().join(".jin");
    assert_eq!(fs::read_to_string(base.join(format!("receipts/unit/{id}.json"))).unwrap(), sealed.text);
    assert_eq!(fs::read_to_string(base.join(format!("receipts/unit/{id}.scope"))).unwrap(), "\"reproduce\"");
    assert_eq!(fs::read(base.join(format!("logs/{id}.log"))).unwrap(), b"the log");
    assert!(base.join(format!("results/{id}.json")).exists());
    let shared = repo.path().join("validation/jin/unit");
    let mut files: Vec<String> =
        fs::read_dir(&shared).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    files.sort();
    // `printf 't::a\nt::b\n' | shasum -a 256`, first 16 hex.
    assert_eq!(files, [format!("{}.json", whole.receipt.id), "tests-f8e08e6e40014a40.txt".to_owned()]);
    assert_eq!(fs::read_to_string(shared.join(format!("{}.json", whole.receipt.id))).unwrap(), whole.text);
    let stored = store.receipt(id).unwrap();
    assert_eq!((stored.scope, stored.in_directory), (RunScope::Reproduce, false));
    assert_eq!(store.results(id), Some(results));
    assert_eq!(store.test_names(id), Some(vec!["t::c".to_owned()]));
}

#[test]
fn a_reach_receipt_is_shared_from_a_whole_or_reach_run_and_any_other_run_stays_in_the_store_with_its_scope() {
    // Each row: case, whether the receipt carries a reach member, the scope passed, whether it is shared, the scope
    // kept in the store and its scope file's text.
    let rows = [
        ("a reach receipt run as Reach", true, RunScope::Reach, true, RunScope::Reach, "\"reach\""),
        ("a reach receipt run as Whole", true, RunScope::Whole, true, RunScope::Reach, "\"reach\""),
        ("a plain receipt run as Reach", false, RunScope::Reach, false, RunScope::Reach, "\"reach\""),
        ("a reach receipt run as Failed", true, RunScope::Failed, false, RunScope::Failed, "\"failed\""),
        ("a reach receipt run as Reproduce", true, RunScope::Reproduce, false, RunScope::Reproduce, "\"reproduce\""),
    ];
    for (case, reach, scope, shared, kept, scope_text) in rows {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        // The earlier and later whole runs are of other code than the reach receipt, so each replaces the other.
        let (earlier, names) = of_code(1, "e0e0", &["t::a"]);
        let (earlier, _) = publish_fixture(&mut store, &earlier, &names, RunScope::Whole, b"", &json!({})).unwrap();
        let (plain, names) = test_receipt("unit", "linux-x86_64", 2, Verdict::Proven, &["t::a"]);
        let sealed = if reach { test_reach_receipt(&plain, "b45e") } else { plain };

        let (sealed, published) = publish_fixture(&mut store, &sealed, &names, scope, b"", &json!({})).unwrap();

        let id = sealed.receipt.id.clone();
        let removed = if shared { vec![earlier.receipt.id.clone()] } else { Vec::new() };
        assert_eq!(published, Published { shared, removed }, "{case}");
        let base = repo.path().join(".jin");
        assert_eq!(fs::read_to_string(base.join(format!("receipts/unit/{id}.scope"))).unwrap(), scope_text, "{case}");
        assert_eq!(repo.path().join(format!("validation/jin/unit/{id}.json")).exists(), shared, "{case}");
        let stored = store.receipt(&id).unwrap();
        assert_eq!((stored.scope, stored.in_directory), (kept, shared), "{case}");

        let (later, names) = of_code(3, "d1ff", &["t::b"]);
        let (_, published) = publish_fixture(&mut store, &later, &names, RunScope::Whole, b"", &json!({})).unwrap();
        let replaced = if shared { id.clone() } else { earlier.receipt.id.clone() };
        assert_eq!(published, Published { shared: true, removed: vec![replaced] }, "{case}: later whole run");
        let stored = store.receipt(&id).unwrap();
        assert_eq!((stored.scope, stored.in_directory), (kept, false), "{case}: later whole run");
    }
}

#[test]
fn a_kept_receipt_has_its_files_digests_beside_it_and_a_failed_receipt_write_leaves_none() {
    let two = BTreeMap::from([("src/a.rs".to_owned(), "d1".to_owned()), ("src/b.rs".to_owned(), "d2".to_owned())]);
    let rows = [
        ("the receipt is written", two.clone(), false),
        ("the receipt has no files", BTreeMap::new(), false),
        ("the receipt write fails", two.clone(), true),
    ];
    for (case, files, blocked) in rows {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let base = repo.path().join(".jin");
        if blocked {
            fs::write(base.join("receipts/unit"), b"").unwrap();
        }
        let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
        let mut receipt = sealed.receipt;
        receipt.code.files = files.clone();
        let sealed = seal_receipt(receipt);

        let published = publish_fixture(&mut store, &sealed, &names, RunScope::Failed, b"the log", &json!({}));

        let digests: Vec<OsString> =
            fs::read_dir(base.join("digests")).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        if blocked {
            assert!(published.is_err(), "{case}");
            assert_eq!(digests, Vec::<OsString>::new(), "{case}");
            assert_eq!(fs::read_dir(base.join("logs")).unwrap().count(), 0, "{case}");
            continue;
        }
        let (sealed, _) = published.unwrap();
        let id = &sealed.receipt.id;
        if files.is_empty() {
            assert_eq!(store.kept_digests(id), None, "{case}");
            assert_eq!(digests, Vec::<OsString>::new(), "{case}");
        } else {
            assert_eq!(store.kept_digests(id), Some(two.clone()), "{case}");
            assert_eq!(digests, [OsString::from(format!("{id}.json"))], "{case}");
        }
        let mut in_receipts: Vec<String> = fs::read_dir(base.join("receipts/unit"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        in_receipts.sort();
        assert_eq!(in_receipts, [format!("{id}.json"), format!("{id}.scope")], "{case}");
        assert_eq!(fs::read_dir(base.join("receipts")).unwrap().count(), 1, "{case}");
    }
}

fn files_under(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| if path.is_dir() { files_under(&path) } else { vec![path] })
        .collect()
}

#[test]
fn a_not_settled_store_refuses_a_publish_and_writes_nothing() {
    let rows = [("publish_staged", false), ("publish_staged_locked", true)];
    for (case, locked) in rows {
        let repo = TempDir::new().unwrap();
        let source = TempDir::new().unwrap();
        let log_path = source.path().join("run.log");
        fs::write(&log_path, b"abc").unwrap();
        let mut store = open_store_mode(repo.path(), ReceiptsMode::NotSettled).unwrap();
        let staged = store.stage_log_path(&log_path).unwrap();
        let (plain, test_names) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
        let mut receipt = plain.receipt;
        receipt.log = staged.log.clone();
        let sealed = seal_receipt_built(receipt, "build-one");
        let id = sealed.receipt.id.clone();
        let output = StagedRunOutput { sealed, test_names, scope: RunScope::Whole, staged, results: json!({}) };
        let index_before = fs::read(repo.path().join(".jin/index.json")).ok();

        let refused = if locked {
            match store.publish_staged_locked("unit", false, Duration::ZERO, &mut |_| {}, output) {
                Err(PublishLockedError::Publish(error)) => error,
                other => panic!("{case}: {other:?}"),
            }
        } else {
            store
                .publish_staged(&output.sealed, &output.test_names, output.scope, output.staged, &output.results)
                .unwrap_err()
        };

        assert_eq!(refused, PublishError::NotSettled, "{case}");
        let base = repo.path().join(".jin");
        assert_eq!(files_under(&repo.path().join("validation/jin")), Vec::<PathBuf>::new(), "{case}");
        assert_eq!(files_under(&base.join("receipts")), Vec::<PathBuf>::new(), "{case}");
        assert_eq!(files_under(&base.join("tmp")), Vec::<PathBuf>::new(), "{case}");
        assert!(!base.join(format!("logs/{id}.log")).exists(), "{case}");
        assert!(!base.join(format!("results/{id}.json")).exists(), "{case}");
        assert!(!base.join("lock").exists(), "{case}");
        assert_eq!(files_under(&base.join("locks")), Vec::<PathBuf>::new(), "{case}");
        assert_eq!(files_under(&base.join("digests")), Vec::<PathBuf>::new(), "{case}");
        assert_eq!(files_under(&base.join("marks")), Vec::<PathBuf>::new(), "{case}");
        assert_eq!(fs::read(base.join("index.json")).ok(), index_before, "{case}");
    }
}

#[test]
fn a_not_settled_store_refuses_a_write_back_and_writes_nothing() {
    let repo = TempDir::new().unwrap();
    let (plain, names) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
    let signed = seal_receipt_built(plain.receipt, "build-one");
    let mut local = open_store_mode(repo.path(), ReceiptsMode::Local { ccjin: "0.5.8".into() }).unwrap();
    let (sealed, _) =
        publish_fixture(&mut local, &signed, &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
    drop(local);
    let mut store = open_store_mode(repo.path(), ReceiptsMode::NotSettled).unwrap();
    let id = &sealed.receipt.id;
    assert_eq!(store.test_names(id), Some(names.clone()));
    let before = files_under(repo.path());

    let error = store
        .write_back_narrowed_locked_parallel(id, &Narrowing::default(), false, Duration::ZERO, &mut |_| {})
        .unwrap_err();

    assert_eq!(error.get_ref().and_then(|inner| inner.downcast_ref::<PublishError>()), Some(&PublishError::NotSettled));
    assert_eq!(files_under(repo.path()), before);
}

#[test]
fn a_not_settled_store_answers_false_for_a_receipt_a_later_directory_one_stands_over_and_writes_nothing() {
    let repo = TempDir::new().unwrap();
    let (plain, names) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
    let signed = seal_receipt_built(plain.receipt, "build-one");
    let mut local = open_store_mode(repo.path(), ReceiptsMode::Local { ccjin: "0.5.8".into() }).unwrap();
    let (earlier, _) =
        publish_fixture(&mut local, &signed, &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
    drop(local);
    let (plain, later_names) = test_receipt("unit", &current_platform(), 2, Verdict::Proven, &["t::a"]);
    let signed = seal_receipt_built(plain.receipt, "build-one");
    let mut shared = open_store(repo.path()).unwrap();
    let (later, _) = publish_fixture(&mut shared, &signed, &later_names, RunScope::Whole, b"", &json!({})).unwrap();
    drop(shared);
    assert!(repo.path().join(format!("validation/jin/unit/{}.json", later.receipt.id)).exists());
    let mut store = open_store_mode(repo.path(), ReceiptsMode::NotSettled).unwrap();
    assert_eq!(store.test_names(&earlier.receipt.id), Some(names.clone()));
    let before = files_under(repo.path());

    let answer = store.write_back_narrowed_locked_parallel(
        &earlier.receipt.id,
        &Narrowing::default(),
        false,
        Duration::ZERO,
        &mut |_| {},
    );

    assert!(!answer.unwrap());
    assert_eq!(files_under(repo.path()), before);
}

#[test]
fn a_local_not_available_publish_leaves_the_runs_log_as_it_was() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store_mode(repo.path(), ReceiptsMode::Local { ccjin: "0.5.8".into() }).unwrap();
    let runs_log = repo.path().join("validation/jin/unit/runs.log");
    let (proven, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
    publish_fixture(&mut store, &proven, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let before = fs::read(&runs_log).unwrap();

    let (missing, names) = test_receipt("unit", "linux-x86_64", 2, Verdict::NotAvailable, &["t::a"]);
    publish_fixture(&mut store, &missing, &names, RunScope::Whole, b"", &json!({})).unwrap();

    let after = fs::read(&runs_log).unwrap();
    assert_eq!(after, before);
    assert!(!String::from_utf8(after).unwrap().lines().any(|line| line.contains("not-available")));
}
