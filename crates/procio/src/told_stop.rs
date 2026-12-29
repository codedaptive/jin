#[derive(Debug, Default)]
pub struct ToldStop {
    termed: bool,
}

impl ToldStop {
    pub fn due(&mut self, term: impl FnOnce()) -> bool {
        self.step(crate::stop_requested(), crate::stop_due(), term)
    }

    pub fn sent(&self) -> bool {
        self.termed
    }

    pub fn step(&mut self, requested: bool, due: bool, term: impl FnOnce()) -> bool {
        if requested && !due && !self.termed {
            self.termed = true;
            term();
        }
        due
    }
}

#[cfg(test)]
#[path = "told_stop_tests.rs"]
mod tests;
