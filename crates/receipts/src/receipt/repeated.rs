use serde::{Deserialize, Serialize};

use super::Number;

/// What a `ccjin reproduce` run repeated (spec s7, `reproduces`): a receipt, by its id, or a number claimed
/// elsewhere. Written `{"receipt":"<id>"}` or `{"claim":{..}}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Repeated {
    Receipt(String),
    Claim(Number),
}
