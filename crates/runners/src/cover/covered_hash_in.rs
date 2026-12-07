//! `covered_hash_in`: the covered-code hash of a check, taken from one folder read.

use checks::Check;

use super::covered_hash::covered_hash;
use super::{EntriesReader, FolderRead};

/// The hash-only call, for read-only callers such as status: the same hash as `covered_code_in(folder, check)?.hash`,
/// borrowing the read, so none of the read's entries is copied into a `CoveredCode` (the covered subset is still
/// copied inside `covered_hash`, because `receipts::code_hash` takes owned entries in a slice). A package cover reads
/// its manifests through `EntriesReader::at` with the read's `root`. Its only error is the same per-check one: a
/// package cover that cannot be resolved, a manifest that cannot be read included. Not for a run's before-hash: each
/// run takes its own read before and after it (spec s8).
pub fn covered_hash_in(folder: &FolderRead, check: &Check) -> Result<String, String> {
    covered_hash(&folder.entries, &EntriesReader::at(&folder.root, &folder.entries), check)
}
