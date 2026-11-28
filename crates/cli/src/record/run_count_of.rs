//! run_count_of: one check's share of the tokens-saved count, from its receipt (spec s16).
use receipts::Receipt;

use crate::savings::RunCount;

/// The receipt's check id, its own id, its log's length in characters (the raw output the run printed, or that an
/// answering receipt saved printing again) and its wall seconds rounded to whole seconds; `ran` says whether this
/// call ran the check.
pub fn run_count_of(receipt: &Receipt, ran: bool) -> RunCount {
    RunCount {
        check: receipt.check.id.clone(),
        chars: receipt.log.chars,
        // `as` is the one conversion from a float to an integer; it saturates, so no wall time overflows it.
        seconds: receipt.time.wall_seconds.round() as u64,
        ran,
        receipt: receipt.id.clone(),
    }
}
