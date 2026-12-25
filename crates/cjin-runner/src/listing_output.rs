use crate::Ended;

impl Ended {
    pub(crate) fn listing_output(self, what: &str, reason: &str) -> Result<String, String> {
        let prefix = self.status.map_or("", |status| crate::build_prefix(status.code(), crate::exit_signal(&status)));
        self.output(what, reason).map_err(|error| {
            if crate::at_bound(&error) || crate::ended_by_stop(&error) {
                error
            } else {
                format!("{prefix}{error}")
            }
        })
    }
}
