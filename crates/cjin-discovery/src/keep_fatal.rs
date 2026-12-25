use crate::Refused;

impl Refused {
    pub(crate) fn keep_fatal(&mut self, source: String, message: String, whole: String, cause: String) {
        let cause = listing_cause(cause);
        if let Some(text) = cause.strip_prefix("4:") {
            self.faulted.push((source, text.to_owned()));
            return;
        }
        self.fatal.get_or_insert(cause);
        self.messages.push(message);
        self.whole.push(whole);
    }
}

fn listing_cause(cause: String) -> String {
    if cause.starts_with("1:") {
        return cause;
    }
    let text = crate::listing_text(&cause);
    if cjin_cases::ToolFault::from_text(text).is_some() {
        format!("4:{text}")
    } else {
        format!("1:{text}")
    }
}
