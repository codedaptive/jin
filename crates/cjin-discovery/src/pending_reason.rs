use crate::diagnosis::diagnosis;
use crate::Refused;

impl Refused {
    pub(super) fn pending_reason(&mut self, source: &str, message: String, lines: Vec<(String, String)>, picked: &dyn Fn(&str) -> bool) -> String {
        let (selected, other): (Vec<_>, Vec<_>) = lines.into_iter().partition(|(test, _)| picked(test));
        if !selected.is_empty() {
            self.fatal.get_or_insert_with(|| diagnosis(selected, message.clone()));
        }
        let reason = format!("{source}: {message}");
        let diagnosis = diagnosis(other, message);
        if let Some(finding) = diagnosis.strip_prefix("1:") {
            if !self.messages.contains(&reason) {
                self.messages.push(reason);
            }
            self.findings.push(finding.to_owned());
            finding.to_owned()
        } else {
            self.messages.push(reason.clone());
            reason
        }
    }
}
