use crate::Refused;

impl Refused {
    pub(crate) fn record_stop(&mut self, source: String, message: String) {
        self.failed.push(source.clone());
        self.messages.push(format!("{source}: {message}"));
        self.stopped = Some((source, message));
    }
}
