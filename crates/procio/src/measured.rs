#[derive(Debug, Clone, PartialEq)]
pub struct Measured<T> {
    pub run: T,
    pub other_load: Option<f64>,
}
