/// The most characters a failing test's message, or a reason, keeps in a shared receipt. The receipt only needs
/// enough to recognise the failure and compare runs; the whole output stays in the store's log, which is never
/// shared, and a fixed cut keeps a runaway message from bloating every clone of the repository.
pub const MESSAGE_LIMIT: usize = 2000;
