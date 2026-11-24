//! run_narrowing: which receipts may answer `tn run` (D-jin-signing-skip, cli row).
use crate::build_id::this_build;
use receipts::Narrowing;

/// Only receipts made by this build and validly signed by it count for `tn run`, so a rebuild runs each check once
/// before it answers from a receipt again. Nothing else narrows the run's answer.
pub(crate) fn run_narrowing() -> Narrowing {
    Narrowing { build: Some(this_build().to_owned()), require_signature: true, ..Default::default() }
}
