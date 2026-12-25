use crate::{bounded_listing::bounded_listing, diagnosis::diagnosis, Refused};

impl Refused {
    pub(crate) fn pending_reason(&mut self, source: &str, message: String, lines: Vec<(String, String)>, picked: &dyn Fn(&str) -> bool) -> String {
        let (selected, other): (Vec<_>, Vec<_>) = lines.into_iter().partition(|(test, _)| picked(test));
        let stopped = !selected.is_empty();
        if stopped {
            let whole = diagnosis(selected, message.clone());
            let stop = bounded_listing(&whole);
            self.messages.push(named(source, &stop));
            self.whole.push(named(source, &whole));
            if self.fatal.is_none() {
                self.fatal = Some(stop);
                self.fatal_source = Some(source.to_owned());
            }
        }
        let composed = diagnosis(other, message);
        let shown = bounded_listing(&composed);
        if !stopped {
            self.messages.push(named(source, &shown));
            self.whole.push(named(source, &composed));
        }
        let Some(finding) = shown.strip_prefix("1:") else { return format!("{source}: {shown}") };
        if stopped {
            self.findings.push(finding.to_owned());
        }
        finding.to_owned()
    }
}

fn named(source: &str, text: &str) -> String {
    format!("{source}: {}", text.strip_prefix("1:").unwrap_or(text))
}
