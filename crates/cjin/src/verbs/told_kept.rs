use cjin_report::Report;

pub(super) fn told_kept(line: Option<String>, ended: usize, kept: bool) -> Option<String> {
    let mut report = Report { findings: line.into_iter().collect(), ..Report::default() };
    report.complete_ending(kept, ended);
    report.findings.pop()
}
