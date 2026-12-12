use std::path::Path;

use ccvcslib::{GitVcs, Vcs};
use checks::Check;

use super::{governing_receipt, read_commit, CheckRead, CommitReceipt, ProofError};
use crate::directory::check_folder_candidates;
use crate::lookup::{check_rules_of, CheckRules, Narrowing};
use crate::platform::current_platform;
use crate::receipt::{Reach, Receipt, ReceiptFileError, Verdict};

/// The reach member a `--reach <base>` run of `check` carries (spec s13), from commit `base` alone (`read_commit`,
/// with `pinning`), under `narrowing`'s `build` and `flaky_ok`: `Some` when the base's governing whole-run receipt of
/// the check is a pass (`proven`, or `flaky` where flaky counts for the run's check: `check.flaky_ok`, from the
/// `jin.toml` in front of the run, not the base's, or `narrowing.flaky_ok`, spec s9, s12), made on this platform, and its
/// definition hash is `definition_hash` (the check's now). `base` is
/// resolved once, and the member's `base` is that commit's full id. Its `tests` are empty: the caller fills them. Its
/// `base_receipt` is the receipt's JSON parsed from the bytes the commit holds, never the struct written again, so
/// every member it carries stays and its `id` still matches its text.
///
/// The receipt governs among the base's receipts of the check from this platform only, under the check's rules with
/// its named platforms set aside (the base is this platform's own run; a check naming other platforms does not hide
/// it) and its `flaky_ok` the run's, on the check's key at the base (`governing_receipt`), with only `narrowing`'s
/// `build` and `flaky_ok` applied (its `here`
/// is not read: the platform is matched above, tools not at all): the base governs only when the newest base receipt on
/// this platform is admitted (`narrowing_admits`: validly build-signed, and of that build when `build` is set); a
/// refused newest one leaves no base, and older ones are not reached. So a reach run that counting will narrow the
/// same way carries a base `narrowing_admits` accepts, never an unsigned one it would refuse on every later run. A
/// reach receipt never governs, a `fresh` check's receipt never counts there, and a governing receipt that is not a
/// pass gives `None`. `Ok(None)` also when the base holds no sound check with `check.id`; when any file in one of the
/// check's folders at the base is refused (git cannot read its blob, or it is not JSON, its name does not match its
/// text, or it is not a receipt's shape): Jin cannot read its platform and start time as a receipt's, so it might be
/// the newest attempt and a pass cannot hide it (spec s7, s9); and when the governing receipt's blob, read again here,
/// cannot be read. A refused file outside the check's folders has no effect. A read error passes through:
/// `ProofError::NoSuchCommit` when `base` names no commit, else git failing to list the base or to read its check
/// files, a Cargo.toml or a covered link, or a check's key or a package cover failing at the base.
pub fn base_receipt_at_narrowed(
    repo: &Path,
    base: &str,
    check: &Check,
    definition_hash: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
    narrowing: &Narrowing,
) -> Result<Option<Reach>, ProofError> {
    let read = read_commit(repo, base, pinning)?;
    if refused_in_folders(&read.refused, &check.id) {
        return Ok(None);
    }
    let Some(at) = read.checks.iter().find(|at| at.check.id == check.id) else {
        return Ok(None);
    };
    let Some(found) = proven_base(at, check, definition_hash, narrowing) else {
        return Ok(None);
    };
    let Some(bytes) =
        GitVcs::default().stored_contents(repo, std::slice::from_ref(&found.id)).ok().and_then(|mut blobs| blobs.pop())
    else {
        return Ok(None);
    };
    // These bytes are the blob the receipt was parsed from when the commit's receipts were read (git stores a blob
    // under the id of its content), so this parse does not fail.
    let Ok(base_receipt) = serde_json::from_slice(&bytes) else {
        return Ok(None);
    };
    Ok(Some(Reach {
        base: read.commit.clone(),
        tests: Vec::new(),
        base_receipt,
        completeness: Vec::new(),
    }))
}

/// Whether any refused file, whatever the refusal (git could not read its blob, or its text is not a receipt), lies in
/// one of `check_id`'s folders (`check_folder_candidates`: the hashed one and the raw-id one).
fn refused_in_folders(refused: &[ReceiptFileError], check_id: &str) -> bool {
    let folders = check_folder_candidates(check_id);
    refused.iter().any(|error| {
        let path = match error {
            ReceiptFileError::Io { path, .. }
            | ReceiptFileError::NotJson { path }
            | ReceiptFileError::NameMismatch { path, .. }
            | ReceiptFileError::BadShape { path, .. } => path,
        };
        folders.iter().any(|folder| path.starts_with(folder))
    })
}

/// The base's governing receipt of the check `at` reads, under `narrowing`'s `build` and `flaky_ok` and the run's
/// `check.flaky_ok`, with its blob id, when it is a whole run from this platform under `definition_hash` that is
/// `proven`, or `flaky` where flaky counts (only then does a `flaky` one govern).
fn proven_base<'a>(
    at: &'a CheckRead,
    check: &Check,
    definition_hash: &str,
    narrowing: &Narrowing,
) -> Option<&'a CommitReceipt> {
    let platform = current_platform();
    let own: Vec<&CommitReceipt> = at.receipts.iter().filter(|read| read.receipt.platform == platform).collect();
    let receipts: Vec<Receipt> = own.iter().map(|read| read.receipt.clone()).collect();
    let rules = CheckRules { platforms: Vec::new(), flaky_ok: check.flaky_ok, ..check_rules_of(&at.check) };
    let governing = governing_receipt(&receipts, &at.key, &rules, narrowing)?;
    let pass = matches!(governing.outcome.verdict, Verdict::Proven | Verdict::Flaky);
    if !pass || governing.check.definition_hash != definition_hash {
        return None;
    }
    own.into_iter().find(|read| read.receipt.id == governing.id)
}
