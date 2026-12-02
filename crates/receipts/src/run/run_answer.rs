use crate::receipt::Receipt;
use crate::store::Published;

/// How a call under the lock was answered: by its own run, or, when it waited, by the receipt the caller that
/// held the lock published for the same key.
#[derive(Clone, Debug, PartialEq)]
pub enum RunAnswer {
    Ran { receipt: Receipt, published: Published },
    AnsweredByFirst(Receipt),
}
