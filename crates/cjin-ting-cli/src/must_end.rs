use crate::CliTing;

impl CliTing {
    pub(crate) fn must_end(&self) -> bool {
        self.past_deadline() || cjin_runner::stop_requested()
    }
}
