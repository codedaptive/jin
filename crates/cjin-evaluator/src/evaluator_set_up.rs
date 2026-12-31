use super::{Evaluator, SetupFault};

impl Evaluator {
    pub fn set_up(self) -> Result<Evaluator, Vec<SetupFault>> {
        let mut faults = Vec::new();
        if let Err(error) = &self.real_top {
            faults.push(SetupFault::WorktreeUnresolved { folder: self.top.clone(), error: error.clone() });
        }
        if faults.is_empty() {
            return Ok(self);
        }
        Err(faults)
    }
}
