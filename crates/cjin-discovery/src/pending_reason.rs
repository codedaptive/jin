use crate::{bounded_listing::bounded_listing, diagnosis::diagnosis, Refused};

impl Refused {
    pub(crate) fn pending_reason(&mut self, source: &str, message: String, lines: Vec<(String, String)>, picked: &dyn Fn(&str) -> bool) -> String {
        let (selected, other): (Vec<_>, Vec<_>) = lines.into_iter().partition(|(test, _)| picked(test));
        let stopped = !selected.is_empty();
        if stopped {
            let whole = diagnosis(selected, message.clone());
            let stop = bounded_listing(&whole);
            self.messages.push(format!("{source}: {}", stop.strip_prefix("1:").unwrap_or(&stop)));
            self.whole.push(format!("{source}: {}", whole.strip_prefix("1:").unwrap_or(&whole)));
            if self.fatal.is_none() {
                self.fatal = Some(stop);
                self.fatal_source = Some(source.to_owned());
            }
        }
        let composed = diagnosis(other, message);
        let shown = bounded_listing(&composed);
        if let Some(finding) = shown.strip_prefix("1:") {
            self.findings.push(finding.to_owned());
            return finding.to_owned();
        }
        let reason = format!("{source}: {shown}");
        if !stopped {
            self.messages.push(reason.clone());
            self.whole.push(format!("{source}: {composed}"));
        }
        reason
    }
}
