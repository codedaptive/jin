use super::StoreIndex;

/// Whether `a` and `b` hold the same entries: their files, receipts, store copies that are not receipts and
/// `replaces`. Their version and build time are left out, since an index is saved only when an entry changes, never
/// for its build time alone (spec s7).
pub(super) fn same_entries(a: &StoreIndex, b: &StoreIndex) -> bool {
    a.files == b.files && a.receipts == b.receipts && a.refused_copies == b.refused_copies && a.replaces == b.replaces
}
