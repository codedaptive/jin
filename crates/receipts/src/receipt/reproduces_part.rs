use serde::{Deserialize, Serialize};

use super::Repeated;

/// A `ccjin reproduce` run's part (spec s7, s14): what it repeated, the tolerance it used and whether it agreed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReproducesPart {
    pub repeats: Repeated,
    /// How far apart two numbers may be, as a fraction: 0.1 is 10%.
    pub tolerance: f64,
    pub agreed: bool,
}
