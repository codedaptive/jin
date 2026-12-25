use crate::{bounded_listing::bounded_listing, diagnosis::diagnosis, Refused};

impl Refused {
    pub(crate) fn pending_reason(&mut self, source: &str, message: String, lines: Vec<(String, String)>, picked: &dyn Fn(&str) -> bool) -> String {
        let (selected, other): (Vec<_>, Vec<_>) = lines.into_iter().partition(|(test, _)| picked(test));
        if !selected.is_empty() {
            let whole = diagnosis(selected, message.clone());
            let stop = bounded_listing(&whole);
            self.messages.push(format!("{source}: {}", stop.strip_prefix("1:").unwrap_or(&stop)));
            self.whole.push(format!("{source}: {}", whole.strip_prefix("1:").unwrap_or(&whole)));
            self.fatal.get_or_insert(stop);
        }
        let composed = diagnosis(other, message.clone());
        let shown = bounded_listing(&composed);
        if let Some(finding) = shown.strip_prefix("1:") {
            self.findings.push(finding.to_owned());
            finding.to_owned()
        } else {
            let reason = format!("{source}: {shown}");
            self.messages.push(reason.clone());
            self.whole.push(format!("{source}: {composed}"));
            reason
        }
    }
}
