//! shared_folder: where a shared receipt's file is in validation/tensile/, as repo-relative text. No sibling unit
//! test: it reads a real store on disk; its tests are the ZITs integration::show_verb_legacy_tests,
//! run_verb_answer_tests and reproduce_verb_tests.
use crate::slash_text;
use receipts::Store;
use std::path::Path;

/// The folder receipt `id`'s file is in under validation/tensile/, relative to `top` (the repository root `store` was
/// opened at) and '/'-separated: the folder receipts finds it in (`Store::receipt_folder`), its check's folder or the
/// legacy folder named by the raw check id. `None` when the receipt is not in validation/tensile/.
pub(super) fn shared_folder(store: &Store, top: &Path, id: &str) -> Option<String> {
    let stored = store.receipt(id).filter(|stored| stored.in_directory)?;
    Some(slash_text(store.receipt_folder(&stored).strip_prefix(top).ok()?))
}
