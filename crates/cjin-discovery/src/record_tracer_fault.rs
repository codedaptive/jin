use crate::Refused;

impl Refused {
    pub(crate) fn record_tracer_fault(&mut self, source: String, message: String) {
        let line = format!("{source}: {message}");
        self.tracer_faulted.push(source);
        if !self.messages.contains(&line) {
            self.messages.push(line);
        }
    }
}
