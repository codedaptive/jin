//! standing_answer: the receipt that answers one check of `ccjin run`, once it stands where its answer is read from
//! (spec s4, s7). No sibling unit test: it takes the open store a write-back writes into; its tests are the
//! integration group's seam::run_one_integration and integration::run_verb_answer_tests.
use super::answer_written_back::answer_written_back;
use receipts::{Answer, CheckRules, Narrowing, ReceiptKey, Store};
use std::path::Path;

/// `answer`, with the file it was written to when it is written here, relative to `top`, the repository root `store`
/// was opened at. A receipt in validation/jin/, or any
/// receipt of a `local` run (whose receipts are kept in the store), answers as it is, with no file and nothing
/// written. A declared check's receipt in the store alone answers only once `answer_written_back` has it in the
/// directory, or with what answers in its place there (asked on `key` under `rules`, among the receipts `narrowing`
/// admits, `sealed` for `--sealed`); `None` when nothing does, and the caller runs the check or says it is disputed.
/// When the check is parallel (`parallel`, its `parallel` flag), the write-back takes only the check's lock, then the
/// index lock, so it does not wait for other checks in the folder; otherwise it takes the folder's lock first
/// (spec s11).
#[allow(clippy::too_many_arguments)]
pub(super) fn standing_answer(
    store: &mut Store,
    top: &Path,
    answer: Answer,
    local: bool,
    key: &ReceiptKey,
    rules: &CheckRules,
    narrowing: &Narrowing,
    sealed: bool,
    parallel: bool,
) -> Option<(Answer, Option<String>)> {
    if answer.in_directory || local {
        return Some((answer, None));
    }
    answer_written_back(store, top, answer, key, rules, narrowing, sealed, parallel)
}
