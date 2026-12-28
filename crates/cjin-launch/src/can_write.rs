use crate::latch::Latch;

impl Latch {
    pub(crate) fn can_write(&self, permit: &dyn cjin_runner::Permit) -> bool {
        self.unusable.get().is_none() && self.refused.get().is_none() && permit.shut_at().is_none()
    }
}

#[cfg(test)]
#[path = "can_write_tests.rs"]
mod tests;
