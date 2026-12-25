use crate::Ended;

impl Ended {
    pub(crate) fn build_output(self, what: &str, reason: &str) -> Result<String, String> {
        let prefix = self.status.map_or("", |status| crate::build_prefix(status.code(), crate::exit_signal(&status)));
        self.output(what, reason).map_err(|error| format!("{prefix}{error}"))
    }
}
