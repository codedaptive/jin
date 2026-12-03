use crate::receipt::StoredReceipt;

use super::{narrowed_for_platforms, Narrowing};

/// The lookup for a check that names no platforms: `narrowed_for_platforms` with none named, so under `here` this
/// platform alone takes part. A caller asking for a check that names `platforms` uses `narrowed_for_platforms` with
/// them.
pub fn narrowed_candidates(candidates: &[StoredReceipt], narrowing: &Narrowing) -> Vec<StoredReceipt> {
    narrowed_for_platforms(candidates, narrowing, &[])
}
