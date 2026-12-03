//! answered_by: a check's standing on its key with the whole check's receipt as its answer (spec s8, `ccjin status`).
use receipts::{Answer, Standing};

/// `standing` with `whole` as its answer. Where `whole` is another platform's receipt, it is also the receipt shown,
/// counted, with its own age at `now_ms`, so the report's age is never this machine's receipt's.
pub(super) fn answered_by(standing: Standing, whole: Option<Answer>, now_ms: u64) -> Standing {
    match whole {
        Some(other) if standing.receipt.as_ref().is_none_or(|own| own.receipt.id != other.receipt.id) => Standing {
            age_ms: Some(now_ms.saturating_sub(other.receipt.time.started_ms)),
            answer: Some(other.clone()),
            receipt: Some(other),
            counts: true,
            ..standing
        },
        whole => Standing { answer: whole, ..standing },
    }
}
