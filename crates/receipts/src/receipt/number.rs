use serde::{Deserialize, Serialize};

/// One named number a `measure` printed, as its line `name=value unit` says (spec s7, `numbers`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Number {
    pub name: String,
    pub value: f64,
    pub unit: String,
}
