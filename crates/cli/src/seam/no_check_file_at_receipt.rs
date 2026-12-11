//! no_check_file_at_receipt: tells a receipt reproduced at its own commit, which holds no jin.toml, from a commit with
//! nothing to prove anywhere, by whether HEAD's tree holds a check file (spec s14).
//! No sibling unit test: it runs git. The ZIT
//! integration::reproduce_at_verb_tests::reproduce_verb_without_at_suggests_head_when_receipt_commit_has_no_check_file
//! covers it.
use std::path::Path;

use super::SeamError;
use crate::args::ReproduceArgs;

/// `NoCheckFileAtReceipt` for `e` when it is `NoCheckFileAt`, `args` reproduces a receipt with no `--at`, and HEAD's
/// tree in the repository at `top` holds a check file (read by `receipts::commit_check_files`; HEAD that cannot be
/// read holds none); else `e` unchanged. Under `--at` the error stays, so the next step is never the command that
/// just failed.
pub(super) fn no_check_file_at_receipt(e: SeamError, args: &ReproduceArgs, top: &Path) -> SeamError {
    match e {
        SeamError::NoCheckFileAt(commit)
            if args.receipt.is_some()
                && args.at.is_none()
                && receipts::commit_check_files(top, "HEAD").is_ok_and(|head| !head.check_files.is_empty()) =>
        {
            SeamError::NoCheckFileAtReceipt(commit)
        }
        e => e,
    }
}
