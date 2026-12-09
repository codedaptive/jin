thread_local! {
    /// How many receipt texts `checked_receipt_value` has parsed on this thread: the seam the one-parse tests read
    /// before and after a call. Per thread, so tests running at once do not count each other's parses.
    pub(crate) static RECEIPT_TEXT_PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
