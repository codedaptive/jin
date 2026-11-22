//! signature_problems: the receipts of signed checks in the working folder that no trusted key has signed, as
//! problems to fix (spec s7 guard 4).
use std::path::Path;

use checks::{Check, Problem};
use receipts::{ReceiptSignature, SignatureError, SignatureStatus, TrustedKeys};

use super::problem_from_signature::{problem_from_signature, DEFAULT_TRUST_REF};
use crate::proof::repo_relative;

/// One problem per receipt file under validation/tensile/<id>/ of each check in `checks` marked `signed`, in check
/// order and then path order, whose `.minisig` does not verify under the trusted keys; the file is named relative to
/// `top`, `/`-separated. The keys are asked of `keys` once, and only when some check is signed: no check signed is
/// no problem and no read. Keys that cannot be read are the one problem, at main.
pub(crate) fn signature_problems(
    top: &Path,
    checks: &[Check],
    keys: &dyn Fn() -> Result<TrustedKeys, SignatureError>,
) -> Vec<Problem> {
    let mut signed = checks.iter().filter(|check| check.signed).peekable();
    if signed.peek().is_none() {
        return Vec::new();
    }
    let keys = match keys() {
        Ok(keys) => keys,
        Err(error) => return vec![problem_from_signature(&error, None)],
    };
    signed
        .flat_map(|check| {
            receipts::check_signatures(top, &check.id, &keys)
                .into_iter()
                .filter(|found| found.status != SignatureStatus::Valid)
                .map(move |found| unsigned_problem(top, &check.id, &found))
        })
        .collect()
}

/// The problem for `found`, a receipt of signed check `id` without a trusted signature.
fn unsigned_problem(top: &Path, id: &str, found: &ReceiptSignature) -> Problem {
    let file = repo_relative(top, &found.path);
    Problem {
        line: 1,
        col: 1,
        what: format!("receipt of signed check {id} has no trusted signature: {}", found.status),
        fix: format!(
            "tn never signs: sign it with minisign under a key in validation/tensile.pub at {DEFAULT_TRUST_REF}, as \
             {file}.minisig"
        ),
        file,
    }
}
