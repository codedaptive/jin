use crate::finding_line::finding_line;

pub(super) fn init_findings(findings: &[String], text: String, undeclared: bool) -> (String, Vec<String>) {
    let mut lines: Vec<_> = findings.iter().map(|f| finding_line(f)).collect();
    if undeclared || lines.is_empty() {
        return (text, lines);
    }
    lines.push(text);
    (lines.join("\n"), Vec::new())
}
