pub(super) fn listing_findings(refused: &cjin_discovery::Refused, said: &[String]) -> Vec<String> {
    let mut lines: Vec<String> = refused.uncollected.iter()
        .map(|file| cjin_report::uncollected_line(&file.root, &file.tool, &file.path, &file.output))
        .collect();
    for finding in &refused.findings {
        if !said.contains(finding) && !lines.contains(finding) {
            lines.push(finding.clone());
        }
    }
    lines
}
