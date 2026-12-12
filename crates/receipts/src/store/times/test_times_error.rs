#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestTimesError {
    NotSettled,
    NotAReceiptId(String),
    Io(String),
}
