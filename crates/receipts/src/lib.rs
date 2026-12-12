//! receipts: one receipt per run, never changed afterwards, and the answer from one.
//!
//! The build signature that tells receipts made by a given build from others (`build`), the covered-code hash and the
//! key (`cover`, `key`), the covered entries from a commit (`entries`), the check files of a commit, the proof at a
//! commit, a reach run's base receipt, the tests a dispute is about at a commit and a reader over a commit's tree
//! (`proof`), the receipt and its id (`receipt`), whether a second run agrees with a receipt or a claim (`reproduce`),
//! the list of test names (`test_names`), the scrub of what a shared receipt may hold (`scrub`), the shared directory
//! `validation/jin/` (`directory`), the local store `.jin/` (`store`), the run locks (`process`, `lock`,
//! `run`), the platform and tools a receipt was made with (`platform`), and which receipt answers a key, the newest
//! that counts, where a check stands on it and whether its receipts disagree (`lookup`). Its questions about a commit
//! (which commit a name is, what the commit's tree holds, the stored contents of its blobs) are asked through ccvcslib.

mod build;
mod cover;
mod digest;
mod directory;
mod entries;
mod key;
mod lock;
mod lookup;
mod platform;
mod process;
mod proof;
mod receipt;
mod reproduce;
mod run;
mod run_log;
mod scrub;
mod store;
mod test_names;
#[cfg(test)]
pub(crate) mod test_repo;

pub use build::{build_key, sign, signature_valid};
pub use cover::{
    blob_id_from_reader, bytes_digest, check_cover_paths, check_cover_rules, code_hash, code_hash_borrowed,
    code_hash_of_digests, covered_entries, entry_digest, file_digests, ignore_matches, is_covered_path, CoverEntry,
    CoverRules, EntryContent,
};
pub use digest::{caller_env_hash, sha256_hex};
pub use directory::{
    check_dir, check_folder_candidates, check_folder_name, legacy_check_folder, read_directory, read_directory_heads,
    read_test_list, test_list_name, write_atomic, DirectoryHeads, DirectoryListing,
};
pub use entries::{commit_entries, EntriesError};
pub use key::{check_definition_hash_with_index, check_key, make_key, DefinitionHash, KeyError, ReceiptKey};
pub use lock::{acquire_lock, run_token_name, LockHeld, RunLock};
pub use lookup::{
    answer_on_platform, changed_since, changed_since_digests, check_rules_of, differing_caller_env, dispute_for_check,
    disputed_tests, flaky_counts, narrowed_candidates, narrowed_for_platforms, newest_counting, reach_answer,
    standing_for_key, unmatched_for_key, whole_check_receipt, Answer, ChangeKind, ChangedFiles, CheckAnswer,
    CheckRules, Dispute, FileChange, Narrowing, Standing,
};
pub use platform::{current_platform, mismatch_of, now_ms, Here, Mismatch, UNREADABLE_VERSION};
pub use process::process_alive;
pub use proof::{
    base_receipt_at, base_receipt_at_narrowed, check_under, commit_check_files, disputed_tests_at_commit,
    proof_at_commit, proof_at_commit_local, proof_at_commit_with, CheckProof, CommitFiles, CommitFilesError, CommitProof,
    CommitReader, LocalProof, NarrowedProof, PackageProblem, ProofError,
};
pub use receipt::{
    duration_word_text, key_of, log_part_from_path, read_full_receipt_file, read_receipt_file, receipt_files,
    receipt_id, receipt_text_without_id, receipt_times, seal_full_receipt, seal_full_receipt_built, seal_receipt,
    seal_receipt_built, verdict_answers, verdict_label, CheckPart, CodePart, CodeSize, DurationWord, Durations,
    FailingTest, FullReceipt, LogPart, NotFinite, Number, Outcome, OutsideEntry, OutsideState, Reach, Receipt,
    ReceiptFileError, ReceiptHead, Repeated, ReproducesPart, RunScope, SealedReceipt, StoredReceipt, TestsPart,
    TimeAnswer, TimePart, Verdict,
};
pub use reproduce::{
    claim_agrees, number_agrees, ran_on_commit_code, receipt_agrees, reproducible_at_commit, verdict_agrees,
    DEFAULT_TOLERANCE,
};
pub use run::{run_locked_staged, RunAnswer, RunError, StagedRunOutput};
pub use run_log::{run_log_line_valid, run_log_problems, RunLogProblem};
pub use scrub::{
    host_name, machine_label, remove_secrets, scrub_full_receipt, scrub_message, scrub_receipt, scrub_test_name,
    scrub_text, ScrubContext, MESSAGE_LIMIT,
};
pub use store::{
    open_store, open_store_mode, PublishError, PublishLockedError, Published, ReceiptsMode, RefusedCopy, StageLogError,
    StagedLog, StartMark, Store, SweepFailure, Swept, TestTime, TestTimesError, MOVED_RESULTS, STORE_DIR, TMP_DIR,
};
pub use test_names::{missing_tests, test_list_hash, test_list_text};
