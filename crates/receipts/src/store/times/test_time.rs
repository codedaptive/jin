use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TestTime {
    pub name: String,
    pub wall_seconds: f64,
}
