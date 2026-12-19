#[derive(Debug, Clone, PartialEq)]
pub struct CheckDeadline {
    pub rows_to_check: usize,
    pub rows_checked: usize,
    pub node: String,
    pub level: String,
    pub seconds_in: f64,
}
