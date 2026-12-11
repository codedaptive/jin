//! adhoc_words: an ad hoc check's command words, read from its stored receipt (spec s4).
use crate::record::{adhoc_check, definition_json};
use checks::CheckIndex;
use receipts::{RunScope, StoredReceipt};

/// The command words of the check `stored` is a receipt of when that check is ad hoc (`ccjin run -- <command>`): its
/// definition's `run` member as an array of strings (`command_words`). The check is ad hoc when the scope is
/// `RunScope::NoCheckFile`, or when the scope is `RunScope::Failed` and the definition is the whole definition the ad
/// hoc check of those words has (`record::adhoc_check`, `record::definition_json`). The receipt's fields do not mark a
/// run with no check file: its scope is the store's `<id>.scope` file beside it, the same `Failed` for any `--failed`
/// run, so its definition alone tells it from a declared check's. A declared check's `--failed` receipt with that
/// same definition, every field included, is named as `ccjin run -- <words>` too, which runs that definition as a
/// whole run with no check file. Empty for any other receipt, and when the definition holds no such `run`.
pub(crate) fn adhoc_words(stored: &StoredReceipt) -> Vec<String> {
    let definition = &stored.receipt.check.definition;
    let Some(words) = crate::command_words(definition) else {
        return vec![];
    };
    let adhoc = match stored.scope {
        RunScope::NoCheckFile => true,
        RunScope::Failed => *definition == definition_json(&adhoc_check(&words), &CheckIndex::new(&[])),
        _ => false,
    };
    if adhoc { words } else { vec![] }
}
