use std::path::Path;

use checks::Check;

use super::{base_receipt_at_narrowed, ProofError};
use crate::lookup::Narrowing;
use crate::receipt::Reach;

/// The reach member a `--reach <base>` run of `check` carries (spec s13), from commit `base` alone (`read_commit`, with
/// `pinning`): `Some` when the base's governing whole-run receipt of the check is `proven` (or `flaky`, where the
/// check's own `flaky_ok` says so), made on this platform, and its definition hash is `definition_hash` (the check's
/// now). `base` is resolved once, and the member's `base` is that commit's full id. Its `tests` are empty: the caller
/// fills them. Its `base_receipt` is the receipt's JSON parsed from the bytes the commit holds, never the struct
/// written again, so every member it carries stays and its `id` still matches its text.
///
/// The receipt governs among the base's receipts of the check from this platform only, under the check's rules with
/// its named platforms set aside (the base is this platform's own run; a check naming other platforms does not hide
/// it), on the check's key at the base (`governing_receipt`), with no `build` and no `--flaky-ok`;
/// `base_receipt_at_narrowed` applies them. A reach receipt never governs, a `fresh` check's receipt never counts
/// there, and a governing receipt that is not a pass gives `None`, as does a newest base receipt without a valid
/// build signature (`narrowing_admits`). `Ok(None)` also when the base holds no sound check with `check.id`, when any
/// file in one of the check's folders at the base is refused, whatever the refusal (it might be the newest attempt),
/// and when the governing receipt's blob, read again, cannot be read. A read error passes through:
/// `ProofError::NoSuchCommit` when `base` names no commit, else git failing to list the base or to read its check
/// files, a Cargo.toml or a covered link, or a check's key or a package cover failing at the base.
pub fn base_receipt_at(
    repo: &Path,
    base: &str,
    check: &Check,
    definition_hash: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
) -> Result<Option<Reach>, ProofError> {
    base_receipt_at_narrowed(repo, base, check, definition_hash, pinning, &Narrowing::default())
}
