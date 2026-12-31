use cjin_cases::ToolFault;

pub(super) fn first_met_last(message: String, faults: &[ToolFault]) -> String {
    faults.iter().skip(1).chain(faults.first()).map(ToolFault::line).fold(message, |mut text, line| {
        if !text.lines().any(|said| said == line) {
            if !text.is_empty() { text.push('\n'); }
            text.push_str(&line);
        }
        text
    })
}
