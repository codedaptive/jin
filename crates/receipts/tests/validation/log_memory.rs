//! Streaming a 200 MB log by path takes under 5 MB of extra heap twice over: `log_part_from_path` counting and hashing
//! it, and staging and publishing it: `Store::stage_log_path` copying, counting and hashing it into the store's `tmp/`,
//! the receipt sealed with the staged `LogPart`, then `Store::publish_staged` renaming it to `logs/<id>.log`, with the
//! index update and the directory's copy inside the same measured span. Threshold at log_memory.rs:20, source verbatim:
//! "Orc-Jin #6225, REQ-90: 200 MB log, under 5 MB extra heap". The log is written in a scratch folder the test makes
//! and removes (TempDir), as is the repository it is published into.

use std::fs::{self, File};
use std::io::{BufWriter, Write};

use serde_json::json;
use tempfile::TempDir;

use receipts::{
    log_part_from_path, open_store, seal_receipt, test_list_hash, CheckPart, Outcome, Receipt, RunScope, TestsPart,
    Verdict,
};

/// 5 MB as 5,000,000 bytes (the source names no base; decimal is the stricter reading).
const THRESHOLD: usize = 5 * 1000 * 1000;
const LOG_BYTES: u64 = 200 * 1000 * 1000;
/// 25 bytes and 17 chars, so 8,000,000 lines make the log exactly `LOG_BYTES`. 65,536 = 25 x 2,621 + 11, so each
/// 64 KiB read ends 11 bytes further along the line than the last; 8 of every 25 reads end inside a '€'.
const LINE: &str = "run t::a ok €€€€\n";
/// 8,000,000 lines x 17 chars.
const LOG_CHARS: u64 = 136_000_000;

#[test]
fn log_by_path_keeps_under_five_mb_extra_heap() {
    let scratch = TempDir::new().unwrap();
    let log = scratch.path().join("run.log");
    let mut writer = BufWriter::with_capacity(64 * 1024, File::create(&log).unwrap());
    for _ in 0..LOG_BYTES / 25 {
        writer.write_all(LINE.as_bytes()).unwrap();
    }
    writer.flush().unwrap();
    drop(writer);
    assert_eq!(fs::metadata(&log).unwrap().len(), LOG_BYTES);

    let (part, peak) = super::memory::extra_heap(|| log_part_from_path(&log).unwrap());
    println!("log heap: log_part_from_path {peak} bytes");
    assert!(peak < THRESHOLD, "log heap: log_part_from_path {peak} bytes, threshold {THRESHOLD} bytes");
    assert_eq!(part.chars, LOG_CHARS);
    // Python's hashlib over the same 8,000,000 lines.
    assert_eq!(part.hash, "c5d9d3697870c96b5c6692085f58847cb51e543d44b161bed840289dc05d362f");

    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let names = vec!["t::a".to_owned()];
    let receipt = Receipt {
        check: CheckPart { id: "log-heap".into(), kind: "test".into(), ..Default::default() },
        outcome: Outcome { verdict: Verdict::Proven, reason: "done".into(), exit_code: Some(0) },
        tests: TestsPart { passed: 1, list: test_list_hash(&names), ..Default::default() },
        platform: "platform-log".into(),
        selection: "all".into(),
        ..Default::default()
    };
    let (sealed, peak) = super::memory::extra_heap(|| {
        let staged = store.stage_log_path(&log).unwrap();
        let sealed = seal_receipt(Receipt { log: staged.log.clone(), ..receipt });
        store.publish_staged(&sealed, &names, RunScope::Whole, staged, &json!({})).unwrap();
        sealed
    });
    println!("log heap: stage_log_path and publish_staged {peak} bytes");
    assert!(peak < THRESHOLD, "log heap: stage_log_path and publish_staged {peak} bytes, threshold {THRESHOLD} bytes");
    let kept = repo.path().join(format!(".jin/logs/{}.log", sealed.receipt.id));
    assert_eq!(fs::metadata(kept).unwrap().len(), LOG_BYTES);
}
