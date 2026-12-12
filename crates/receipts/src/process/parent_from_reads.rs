pub(super) fn parent_from_reads(full: Option<u32>, short: impl FnOnce() -> Option<u32>) -> Option<u32> {
    full.or_else(short)
}
