//! answer_written_back: a declared check's store-only answer, written into validation/jin/ before it answers
//! (spec s7). No sibling unit test: it writes into a real store and directory; its tests are the integration group's
//! seam::answer_written_back_integration (answer_written_back_tests.rs).
use super::run_locked::WAIT_LINE_EVERY;
use super::say_waiting::say_waiting;
use super::shared_folder::shared_folder;
use receipts::{
    answer_on_platform, current_platform, narrowed_for_platforms, Answer, CheckRules, Narrowing, ReceiptKey, Store,
};
use std::io::Write;
use std::path::Path;

/// `answer`, a receipt in the store that is not in validation/jin/, once `write_back_narrowed_locked_parallel` finds it
/// there under `narrowing` (written by it, or by another run first), with its file (`<folder>/<id>.json`, relative to
/// `top`, the repository root the store was opened at, in the folder `shared_folder` finds it in). When nothing is
/// written (a receipt `narrowing` refuses, a store-only kind, test names that cannot be read, or a later receipt of
/// the same key and platform, of any build, already in the directory), the index is read again and what answers now answers, with no
/// file: among the receipts `narrowing` admits for the platforms `rules` names (`narrowed_for_platforms`), the receipt
/// `answer_on_platform` gives on `key` under `rules` on this platform, a sealed run's only when `sealed` (`--sealed`), when it is in the directory and is not the refused
/// receipt. Otherwise `None`, and the caller runs the check; a write or read that fails says so on stderr first. The
/// refused receipt never answers. When the check is parallel (`parallel`, its `parallel` flag), the write-back takes
/// only the check's lock, then the index lock, so it does not wait for other checks in the folder; otherwise it takes
/// the folder's lock first (spec s11).
#[allow(clippy::too_many_arguments)]
pub(super) fn answer_written_back(
    store: &mut Store,
    top: &Path,
    answer: Answer,
    key: &ReceiptKey,
    rules: &CheckRules,
    narrowing: &Narrowing,
    sealed: bool,
    parallel: bool,
) -> Option<(Answer, Option<String>)> {
    let id = &answer.receipt.id;
    match store.write_back_narrowed_locked_parallel(id, narrowing, parallel, WAIT_LINE_EVERY, &mut say_waiting) {
        Ok(true) => {
            let file = shared_folder(store, top, id).map(|folder| format!("{folder}/{id}.json"));
            Some((Answer { in_directory: true, ..answer }, file))
        }
        Ok(false) => later_answer(store, &answer, key, rules, narrowing, sealed),
        Err(error) => {
            // A line that cannot be written to stderr changes nothing: no answer is given.
            let _ = writeln!(std::io::stderr(), "ccjin: cannot write receipt {id} into validation/jin/: {error}");
            None
        }
    }
}

/// What answers `refused`'s check on `key`, among the receipts `narrowing` admits for the platforms `rules` names, once
/// the store's index is read again, when it is in the directory and is not `refused`.
fn later_answer(
    store: &mut Store,
    refused: &Answer,
    key: &ReceiptKey,
    rules: &CheckRules,
    narrowing: &Narrowing,
    sealed: bool,
) -> Option<(Answer, Option<String>)> {
    if let Err(error) = store.refresh() {
        // A line that cannot be written to stderr changes nothing: no answer is given.
        let _ = writeln!(std::io::stderr(), "ccjin: cannot read the receipt index again: {error}");
        return None;
    }
    let receipts = narrowed_for_platforms(&store.receipts(&refused.receipt.check.id), narrowing, &rules.platforms);
    answer_on_platform(&receipts, key, rules, &current_platform())
        .answer
        .filter(|it| (it.receipt.code.sealed || !sealed) && it.in_directory && it.receipt.id != refused.receipt.id)
        .map(|it| (it, None))
}
