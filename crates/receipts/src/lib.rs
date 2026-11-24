//! receipts: one receipt per run, never changed afterwards, and the answer from one.
//!
//! The build signature that tells receipts made by a given build from others (`build`), the covered-code hash and the
//! key (`cover`, `key`), the git layer that reads a repository's trees and blobs (`git`), the covered entries from a
//! commit (`entries`), the proof at a commit and a reach run's base receipt (`proof`), the receipt and its id
//! (`receipt`), whether a second run agrees with a receipt or a claim (`reproduce`), the list of test names
//! (`test_names`), the scrub of what a shared receipt may hold (`scrub`), the shared directory `validation/tensile/`
//! (`directory`), the local store `.tensile/` (`store`), one run at a time per folder (`process`, `lock`, `run`), the
//! platform and tools a receipt was made with (`platform`), which receipt answers a key, the newest that counts, where
//! a check stands on it and whether its receipts disagree (`lookup`), and the trusted keys from
//! `validation/tensile.pub` at a trusted ref with the answer for each receipt's `.minisig`, a receipt's signing and a
//! new key pair (`signature`). git is the one program run here, always through procio.

mod build;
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
mod reproduce;
mod run;
mod scrub;
mod signature;
mod store;
mod test_names;

pub use build::{build_key, sign, signature_valid};
pub use cover::{
    check_cover_paths, check_cover_rules, code_hash, covered_entries, entry_digest, file_digests, ignore_matches,
    CoverEntry, CoverRules, EntryContent,
};
pub use digest::sha256_hex;
pub use directory::{
    check_dir, directory_fingerprint, read_directory, read_test_list, write_atomic, DirectoryListing,
};
pub use entries::{commit_entries, EntriesError};
pub use key::{check_definition_hash_with, check_key, make_key, DefinitionHash, KeyError, ReceiptKey};
pub use lock::{acquire_lock, LockHeld, RunLock};
pub use lookup::{
    answer_on_platform, changed_since, check_rules_of, dispute_for_check, disputed_tests, narrowed_candidates,
    newest_counting, reach_answer, signed_standing_for_key, standing_for_key, Answer, ChangeKind, CheckAnswer,
    CheckRules, Dispute, FileChange, Narrowing, SignedStanding, Standing,
};
pub use platform::{current_platform, now_ms, Here};
pub use process::process_alive;
pub use proof::{
    base_receipt_at, base_receipt_at_narrowed, proof_at_commit, proof_at_commit_trusted, proof_at_commit_with,
    CheckProof, CommitProof, NarrowedProof, PackageProblem, ProofError, SignedProof,
};
pub use receipt::{
    key_of, read_full_receipt_file, read_receipt_file, receipt_id, receipt_text_without_id, seal_full_receipt,
    seal_full_receipt_built, seal_receipt, seal_receipt_built, verdict_answers, verdict_label, CheckPart, CodePart, FailingTest, FullReceipt, LogPart, NotFinite,
    Number, Outcome, Reach, Receipt, ReceiptFileError, Repeated, ReproducesPart, RunScope, SealedReceipt, StoredReceipt,
    TestsPart, TimePart, Verdict,
};
pub use reproduce::{
    claim_agrees, number_agrees, ran_on_commit_code, receipt_agrees, reproducible_at_commit, verdict_agrees,
    DEFAULT_TOLERANCE,
};
pub use run::{run_exclusive, run_exclusive_narrowed, RunAnswer, RunError, RunOutput};
pub use scrub::{
    host_name, looks_secret, machine_label, remove_secrets, scrub_full_receipt, scrub_message, scrub_receipt,
    scrub_test_name, scrub_text, ScrubContext, MESSAGE_LIMIT,
};
pub use signature::{
    check_signatures, key_path_allowed, new_key_pair, read_trusted_keys, sign_receipt, verify_receipt, PublicLine,
    ReceiptSignature, SignatureError, SignatureStatus, SigningKey, SigningKeyError, TrustedKeys,
};
pub use store::{open_store, PublishError, Published, StartMark, Store};
pub use test_names::{missing_tests, test_list_hash, test_list_text};
