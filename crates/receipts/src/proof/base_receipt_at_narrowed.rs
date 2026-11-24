use std::path::Path;

use checks::Check;

use super::{governing_receipt, read_commit, CheckRead, CommitReceipt, ProofError};
use crate::lookup::{check_rules_of, CheckRules, Narrowing};
use crate::platform::current_platform;
use crate::receipt::{Reach, Receipt, Verdict};

/// The reach member a `--reach <base>` run of `check` carries (spec s13), from commit `base` alone (`read_commit`,
/// with `pinning`), under `narrowing`'s build rules: `Some` when the base's governing whole-run receipt of the check
/// is `proven`, made on this platform, and its definition hash is `definition_hash` (the check's now). `base` is
/// resolved once, and the member's `base` is that commit's full id. Its `tests` are empty: the caller fills them. Its
/// `base_receipt` is the receipt's JSON parsed from the bytes the commit holds, never the struct written again, so
/// every member it carries stays and its `id` still matches its text.
///
/// The receipt governs among the base's receipts of the check from this platform only, under the check's rules with
/// its named platforms set aside (the base is this platform's own run; a check naming other platforms does not hide
/// it), on the check's key at the base (`governing_receipt`), with only `narrowing`'s `build` and
/// `require_signature` applied: the base governs only when the newest base receipt on this platform is admitted
/// (`narrowing_admits`: validly build-signed, and of that build when `build` is set); a refused newest one leaves no
/// base, and older ones are not reached. So a reach run that counting will narrow the same
/// way carries a base `narrowing_admits` accepts, never an unsigned one it would refuse on every later run. A reach
/// receipt never governs, a `fresh` check's receipt never counts there, and a governing receipt that is not `proven`
/// gives `None`. `Ok(None)` also when the base holds no sound check with `check.id`. The base receipt's `.minisig`
/// is not checked here: a reach receipt's own signatures cover the base receipt it carries. A read error passes
/// through: `ProofError::NoSuchCommit` when `base` names no commit, else git, a check's key or a package cover failing
/// at the base.
pub fn base_receipt_at_narrowed(
    repo: &Path,
    base: &str,
    check: &Check,
    definition_hash: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
    narrowing: &Narrowing,
) -> Result<Option<Reach>, ProofError> {
    let read = read_commit(repo, base, pinning)?;
    Ok(read.checks.iter().find(|at| at.check.id == check.id).and_then(|at| {
        let found = proven_base(at, definition_hash, narrowing)?;
        // The bytes were parsed once already, when the commit's receipts were read, so this parse does not fail.
        let base_receipt = serde_json::from_slice(&found.bytes).ok()?;
        Some(Reach { base: read.commit.clone(), tests: Vec::new(), base_receipt })
    }))
}

/// The base's governing receipt of the check `at` reads, under `narrowing`'s build rules, with its bytes, when it is
/// a proven whole run from this platform under `definition_hash`.
fn proven_base<'a>(at: &'a CheckRead, definition_hash: &str, narrowing: &Narrowing) -> Option<&'a CommitReceipt> {
    let platform = current_platform();
    let own: Vec<&CommitReceipt> = at.receipts.iter().filter(|read| read.receipt.platform == platform).collect();
    let receipts: Vec<Receipt> = own.iter().map(|read| read.receipt.clone()).collect();
    let rules = CheckRules { platforms: Vec::new(), ..check_rules_of(&at.check) };
    let governing = governing_receipt(&receipts, &at.key, &rules, narrowing)?;
    if governing.outcome.verdict != Verdict::Proven || governing.check.definition_hash != definition_hash {
        return None;
    }
    own.into_iter().find(|read| read.receipt.id == governing.id)
}
