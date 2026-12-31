use super::ProveArgs;
use cjin_report::Report;

pub(crate) fn full_reason(args: &ProveArgs, report: &mut Report) {
    if let Some(because) = args.because.as_ref().filter(|_| report.size.is_none()) {
        report.findings.push(format!("full run: {because}"));
    }
}
