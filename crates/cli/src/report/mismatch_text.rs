//! mismatch_text: the words that say what keeps a receipt from answering on this machine (spec s8).
use receipts::Mismatch;

/// What differs, as `ccjin show` and `ccjin status` name it after the receipt: the platform the receipt was made on
/// and this machine's, or the tool version it records and this machine's ("none" where this machine has none).
pub fn mismatch_text(mismatch: &Mismatch) -> String {
    match mismatch {
        Mismatch::Platform { recorded, current } => format!("was made on {recorded}, this machine is {current}"),
        Mismatch::Tool { name, recorded, current } => {
            format!("records {name} {recorded}, this machine has {}", current.as_deref().unwrap_or("none"))
        }
    }
}
