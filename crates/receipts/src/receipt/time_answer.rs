/// One of a receipt's times as `receipt_times` answers it: the measured seconds, or the word that says why there
/// is no number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimeAnswer {
    Measured(f64),
    Pending,
    NotObserved,
    NotApplicable,
    InvalidOrder,
}
