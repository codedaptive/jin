//! KeyedCover: what one check of `ccjin run` reads before it starts, and the key made from it.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.
use receipts::ReceiptKey;
use runners::CoveredCode;

/// The code the check covers, its definition hash, its key, and its package cover's paths.
pub(super) struct KeyedCover {
    pub covered: CoveredCode,
    pub definition: String,
    pub key: ReceiptKey,
    /// The package cover's paths worked out from the manifests before the run; None for any other cover.
    pub package: Option<Vec<String>>,
}
