use crate::Refused;

impl Refused {
    pub(crate) fn keep_fatal(
        &mut self, held: &mut Vec<(String, String, String)>, source: String,
        message: String, whole: String, cause: String,
    ) {
        let cause = listing_cause(cause);
        let fault = cause.strip_prefix("4:");
        match (self.fatal.as_deref(), fault) {
            (Some(first), Some(text)) if first.starts_with("1:") || first.starts_with("4:") => {
                self.faulted.push((source, text.to_owned()));
                return;
            }
            (Some(first), None) => {
                if let Some(text) = first.strip_prefix("4:") {
                    for (root, line, full) in held.drain(..) {
                        self.messages.retain(|m| m != &line);
                        self.whole.retain(|m| m != &full);
                        self.faulted.push((root, text.to_owned()));
                    }
                    self.fatal = Some(cause);
                }
            }
            (None, _) => {
                if fault.is_some() {
                    held.push((source, message.clone(), whole.clone()));
                }
                self.fatal = Some(cause);
            }
            _ => {}
        }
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
