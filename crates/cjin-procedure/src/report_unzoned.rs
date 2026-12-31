use crate::scope::Scope;
use cjin_report::Report;

pub(crate) fn report_unzoned(scope: &Scope, report: &mut Report) {
    if scope.unzoned.is_empty() {
        return;
    }
    for line in scope.unzoned.values() {
        if !report.findings.contains(line) {
            report.findings.push(line.clone());
        }
    }
    let files = scope.unzoned.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
    report.add_fault(cjin_cases::ToolFault::new(
        "left-out", format!("{files} added to a zone in jin.toml, or declared a level above the zones"),
    ));
}
