//! Validation V-1 (Orc #1623): the time of an index rebuild (`open_store` on a repository with no `.jin/`) plus
//! one answer (`store.receipts` then `answer_on_platform`), over 2,000 receipts in `validation/jin/` (100 checks
//! x 20). After each run, outside the timed span, it asserts the answer and that the rebuilt store holds all 2,000.
//! It prints the median of 5 runs, then fails (panics) when the median exceeds the threshold:
//! threshold 436 ms = 1.5 x 290.7 ms, the first benchmark record (receipts #1682, 2026-11-23, make zone-test-one
//! DIR=crates/receipts/tests/validation, busy queue); set by Orc-Jin, moot Jin validation tests
//! V-2, the time of a proof at a commit with many checks, is in `proven_many_checks`.
//! The heap test, the extra heap of hashing a 65 MiB file through `blob_id_from_reader`, is in `memory`.
//! The proof heap test over a commit of 1,000 files is in `proof_memory`.
//! The lean directory heap test is in `directory_memory`.
//! The lean store heap test is in `store_memory`.
//! The log heap test, publishing and hashing a 200 MB log by path, is in `log_memory`.

mod directory_memory;
mod git;
mod log_memory;
mod memory;
mod proof_memory;
mod proven_many_checks;
mod seed_directory;
mod store_memory;
mod write;

/// `publish_fixture` is test-only in the library, so its source is included here, with the `crate::` paths it uses.
#[path = "../../src/store"]
mod store {
    mod publish_fixture;
    pub(crate) use publish_fixture::publish_fixture;
    pub use receipts::{PublishError, Published, Store};
}
mod receipt {
    pub use receipts::{read_full_receipt_file, seal_full_receipt, seal_full_receipt_built, RunScope, SealedReceipt};
}
mod build {
    pub use receipts::signature_valid;
}

use std::fs;
use std::time::Instant;

use receipts::{answer_on_platform, current_platform, open_store, CheckRules};
use tempfile::TempDir;

use seed_directory::{seed_directory, CHECKS, PER_CHECK};

const RUNS: usize = 5;
/// V-1's threshold for the median, in milliseconds (the header gives its source).
const THRESHOLD_MS: f64 = 436.0;

#[test]
fn v1_store_rebuild_and_answer() {
    let repo = TempDir::new().unwrap();
    let (key, expected) = seed_directory(repo.path());
    let store_dir = repo.path().join(".jin");
    let mut durations = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        // Outside the timed span: with no `.jin/`, `open_store` rebuilds the index from the directory.
        if store_dir.exists() {
            fs::remove_dir_all(&store_dir).unwrap();
        }
        let started = Instant::now();
        let store = open_store(repo.path()).unwrap();
        let receipts = store.receipts("v1-check-000");
        let answer = answer_on_platform(&receipts, &key, &CheckRules::default(), &current_platform());
        durations.push(started.elapsed());
        assert_eq!(receipts.len(), PER_CHECK);
        assert_eq!(answer.answer.unwrap().receipt.id, expected);
        let total: usize = (0..CHECKS).map(|c| store.receipts(&format!("v1-check-{c:03}")).len()).sum();
        assert_eq!(total, CHECKS * PER_CHECK);
    }
    durations.sort();
    let median_ms = durations[RUNS / 2].as_secs_f64() * 1_000.0;
    println!("V-1 store rebuild+answer median {median_ms:.1} ms over {RUNS} runs (2000 receipts)");
    // A panic, not `process::exit`: unwinding drops `repo`, so the seeded repository is removed.
    if median_ms > THRESHOLD_MS {
        panic!("V-1 median {median_ms:.1} ms exceeds the threshold {THRESHOLD_MS:.0} ms");
    }
}
