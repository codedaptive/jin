//! run_count_of: one check's share of the tokens-saved count, from its receipt (spec s16).
use receipts::{receipt_times, Receipt, TimeAnswer};

use crate::savings::RunCount;

/// The receipt's check id, its own id, its log's length in characters (the raw output the run printed, or that an
/// answering receipt saved printing again), when its run started, and its wall seconds as the receipt answers them
/// (None unless measured); `ran` says whether this call ran the check.
pub fn run_count_of(receipt: &Receipt, ran: bool) -> RunCount {
    RunCount {
        check: receipt.check.id.clone(),
        chars: receipt.log.chars,
        started_ms: receipt.time.started_ms,
        wall_seconds: match receipt_times(receipt).wall {
            TimeAnswer::Measured(seconds) => Some(seconds),
            _ => None,
        },
        ran,
        receipt: receipt.id.clone(),
    }
}
