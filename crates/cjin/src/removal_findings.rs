pub(crate) fn removal_findings(findings: &mut Vec<String>) {
    findings.extend(cjin_runner::take_removal_lines());
}
