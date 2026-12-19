use crate::diagnosis::diagnosis;
use crate::Refused;

impl Refused {
    pub(crate) fn pending_reason(&mut self, source: &str, message: String, lines: Vec<(String, String)>, picked: &dyn Fn(&str) -> bool) -> String {
        let (selected, other): (Vec<_>, Vec<_>) = lines.into_iter().partition(|(test, _)| picked(test));
        if !selected.is_empty() {
            self.fatal.get_or_insert_with(|| diagnosis(selected, message.clone()));
        }
        let diagnosis = diagnosis(other, message);
        if let Some(finding) = diagnosis.strip_prefix("1:") {
            self.findings.push(finding.to_owned());
            finding.to_owned()
        } else {
            let reason = format!("{source}: {diagnosis}");
            self.messages.push(reason.clone());
            reason
        }
    }
}
