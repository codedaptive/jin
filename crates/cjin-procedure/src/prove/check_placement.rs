use super::Run;

impl Run<'_> {
    pub(super) fn check_placement(&self) -> Result<(), String> {
        if self.scope.wide.is_some() {
            return Ok(());
        }
        for runner in &self.world.config.runners {
            if let Some(error) = self.world.runners.runner(&runner.kind).ting_not_ready() {
                return Err(crate::ting_error::ting_error(error));
            }
        }
        Ok(())
    }
}
