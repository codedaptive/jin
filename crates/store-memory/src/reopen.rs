use super::{Deadline, Memory};

impl Memory {
    pub fn reopen(&self) -> Memory {
        Self(
            self.0.clone(), Deadline::new(Deadline::DEFAULT), Default::default(), self.3.clone(),
            self.4.clone(), Default::default(), self.6.clone(), self.7.clone(), self.8.clone(), Default::default(),
        )
    }
}
