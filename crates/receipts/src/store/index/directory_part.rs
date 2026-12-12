use std::collections::BTreeMap;

use crate::receipt::StoredReceipt;

use super::IndexedFile;

/// The directory's share of the index: each receipt file with its stamp and outcome, in path order; the receipts
/// those files read as (one per `Ok` outcome, in the same order, `in_directory: true`, scope from `shared_scope`); and
/// the `replaces` of each that names others, by id.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct DirectoryPart {
    pub(super) files: Vec<IndexedFile>,
    pub(super) receipts: Vec<StoredReceipt>,
    pub(super) replaces: BTreeMap<String, Vec<String>>,
}
