use super::Runners;

impl Runners<'_> {
    pub(crate) fn with_watch_mode(self, mode: cjin_rows::WatchMode) -> Self {
        Self {
            cargo: self.cargo.map(|cargo| cargo.with_watch_mode(mode)),
            ..self
        }
    }
}
