//! receipts: one receipt per run, never changed afterwards, and the answer from one.
//!
//! The covered-code hash and the key (`cover`, `key`), the receipt and its id (`receipt`), the list of test
//! names (`test_names`), the scrub of what a shared receipt may hold (`scrub`), the shared directory
//! `validation/tensile/` (`directory`), the local store `.tensile/` (`store`), one run at a time per folder
//! (`process`, `lock`, `run`) and which receipt answers a key (`lookup`). Nothing here runs another program.

mod cover;
mod digest;
mod directory;
mod key;
mod lock;
mod lookup;
mod platform;
mod process;
mod receipt;
mod run;
mod scrub;
mod store;
mod test_names;

pub use cover::{
    code_hash, covered_entries, entry_digest, file_digests, ignore_matches, is_tensile_path, CoverEntry,
    CoverRules, EntryContent,
};
pub use digest::sha256_hex;
pub use directory::{
    check_dir, directory_fingerprint, read_directory, read_test_list, write_atomic, DirectoryListing,
};
pub use key::{make_key, DefinitionHash, KeyError, ReceiptKey};
pub use lock::{acquire_lock, LockHeld, RunLock};
pub use lookup::{answer_for_key, changed_since, Answer, ChangeKind, FileChange};
pub use platform::{current_platform, now_ms};
pub use process::process_alive;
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
