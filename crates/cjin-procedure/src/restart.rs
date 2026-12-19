use cjin_report::Report;

pub(crate) fn keep_met(met: Report, report: &mut Report) {
    for fault in met.faults {
        report.add_fault(fault);
    }
    if let Some(refusal) = met.refusal {
        let mut lines: Vec<_> = report.refusal.iter().flat_map(|text| text.lines()).collect();
        for line in refusal.lines() {
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        report.refusal = Some(lines.join("\n"));
    }
    keep_findings(met.findings, &mut report.findings);
    let mut known: std::collections::BTreeSet<_> = report.ran.iter().map(|r| &r.case.id)
        .chain(report.answered.iter().map(|(case, _)| &case.id))
        .chain(report.pending.iter().map(|(case, _)| &case.id)).cloned().collect();
    for (case, why) in met.pending {
        if known.insert(case.id.clone()) {
            report.pending.push((case, why));
        }
    }
    report.total_unknown |= met.total_unknown;
    report.remaining = report.pending.len();
    report.inventory = report.answered.len() + report.held + report.ran.len() + report.pending.len();
    report.exit = cjin_report::finish::exit_code(report);
}

fn keep_findings(met: Vec<String>, findings: &mut Vec<String>) {
    const IGNORED: &str = "not run; --include-ignored to run them";
    for line in met {
        if drawn(&line) || findings.contains(&line) {
            continue;
        }
        if line.ends_with(IGNORED) && findings.iter().any(|other| other.ends_with(IGNORED)) {
            continue;
        }
        findings.push(line);
    }
}

fn drawn(line: &str) -> bool {
    line.starts_with("Ting") || [
        ": Ting could not place it in a file",
        " around its interface; the zone's receipt is not trusted for it.",
        " tests inside product code; they run as ",
        ": reached only through uncertain edges;",
        " declares no level. Add this line ",
        ", which jin.toml does not list (levels: ",
        ", a zone level, but lies in no zone,",
    ].iter().any(|fragment| line.contains(fragment))
}
