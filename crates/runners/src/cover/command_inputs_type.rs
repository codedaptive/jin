use checks::Check;

use super::OutsideState;

#[derive(Debug, Clone, PartialEq)]
pub struct CommandInputs {
    pub cover: Check,
    pub outside: Vec<OutsideState>,
}
