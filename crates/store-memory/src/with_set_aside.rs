use crate::Memory;
use cjin_store::SetAside;

impl Memory {
    pub fn with_set_aside(mut self, set_aside: SetAside) -> Memory {
        self.4 = Some(set_aside);
        self
    }
}
