//! receipts: one receipt per run, never changed afterwards, and the answer from one.
//!
//! The covered-code hash and the key (`cover`, `key`), the git layer that reads a repository's trees and blobs
//! (`git`), the covered entries from a commit (`entries`), the proof at a commit
//! (`proof`), the receipt and its id (`receipt`), the list of test names (`test_names`), the scrub of what a shared
//! receipt may hold (`scrub`), the shared directory `validation/tensile/` (`directory`), the local store
//! `.tensile/` (`store`), one run at a time per folder (`process`, `lock`, `run`) and which receipt answers a key
//! (`lookup`). git is the one program run here, always through procio.

mod cover;
mod digest;
mod directory;
mod entries;
mod git;
mod key;
mod lock;
mod lookup;
mod platform;
mod process;
mod proof;
mod receipt;
mod run;
mod scrub;
mod store;
mod test_names;

pub use cover::{
    check_cover_paths, check_cover_rules, code_hash, covered_entries, entry_digest, file_digests, ignore_matches,
    CoverEntry, CoverRules, EntryContent,
};
pub use digest::sha256_hex;
pub use directory::{
    check_dir, directory_fingerprint, read_directory, read_test_list, write_atomic, DirectoryListing,
};
pub use entries::{commit_entries, EntriesError};
pub use key::{check_definition_hash, check_key, make_key, DefinitionHash, KeyError, ReceiptKey};
pub use lock::{acquire_lock, LockHeld, RunLock};
pub use lookup::{answer_for_key, changed_since, Answer, ChangeKind, FileChange};
pub use platform::{current_platform, now_ms};
pub use process::process_alive;
pub use proof::{proof_at_commit, CheckProof, CommitProof, PackageProblem, ProofError};
pub use receipt::{
    key_of, read_receipt_file, receipt_id, receipt_text_without_id, seal_receipt, verdict_answers, verdict_label,
    CheckPart, CodePart, FailingTest, LogPart, Outcome, Receipt, ReceiptFileError, RunScope, SealedReceipt,
    StoredReceipt, TestsPart, TimePart, Verdict,
};
pub use run::{run_exclusive, RunAnswer, RunError, RunOutput};
pub use scrub::{
    host_name, looks_secret, machine_label, remove_secrets, scrub_message, scrub_receipt, scrub_test_name,
    scrub_text, ScrubContext, MESSAGE_LIMIT,
};
pub use store::{open_store, PublishError, Published, StartMark, Store};
pub use test_names::{missing_tests, test_list_hash, test_list_text};
