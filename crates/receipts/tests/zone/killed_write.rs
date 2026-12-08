use std::{fs, time::Duration};

use receipts::{
    answer_on_platform, current_platform, key_of, open_store, read_directory, run_locked_staged, seal_receipt,
    CheckRules, Narrowing, RunAnswer, StagedRunOutput, RunScope, StartMark, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::support::receipt;

#[test]
fn killed_write_and_dead_mark_cannot_answer_and_finished_run_clears_mark() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let key = key_of(&sealed.receipt);
    let live_mark = store.mark_start("unit", &key).unwrap();
    assert!(!store.unfinished("unit", &key));
    store.clear_mark(&live_mark).unwrap();
    drop(store);

    fs::write(repo.path().join(".jin/tmp/stray"), b"unfinished").unwrap();
    fs::write(repo.path().join(".jin/tmp/partial.json"), b"{\"id\":").unwrap();
    let mut store = open_store(repo.path()).unwrap();
    assert_eq!(fs::read_dir(repo.path().join(".jin/tmp")).unwrap().count(), 0);
    assert!(read_directory(repo.path()).receipts.is_empty());
    assert!(answer_on_platform(&store.receipts("unit"), &key, &CheckRules::default(), &current_platform()).answer.is_none());

    let dead = StartMark {
        check: "unit".into(),
        key: key.clone(),
        pid: u32::try_from(i32::MAX).unwrap(),
        started_ms: 1,
    };
    fs::write(repo.path().join(".jin/marks/dead.json"), serde_json::to_vec(&dead).unwrap()).unwrap();
    assert!(store.unfinished("unit", &key));
    let log = repo.path().join("run.log");
    fs::write(&log, b"log").unwrap();
    let answer = run_locked_staged(&mut store, "unit", &key, &Narrowing::default(), false, Duration::from_millis(20), &mut |_| {}, |store| {
        let staged = store.stage_log_path(&log).unwrap();
        let mut receipt = sealed.receipt;
        receipt.log = staged.log.clone();
        let sealed = seal_receipt(receipt);
        Ok(StagedRunOutput { sealed, test_names: names, scope, staged, results: json!({}) })
    }).unwrap();
    assert!(matches!(answer, RunAnswer::Ran { .. }));
    assert!(!store.unfinished("unit", &key));
    assert!(answer_on_platform(&store.receipts("unit"), &key, &CheckRules::default(), &current_platform()).answer.is_some());
}
