use cjin_report::Report;

pub(crate) fn record_broken_listings(refused: &mut cjin_discovery::Refused, report: &mut Report) {
    report.build_failed |= !refused.broken.is_empty();
    for (source, diagnosis) in refused.broken.iter().chain(&refused.traced) {
        let (lines, original, bounded) = if let Some(gone) = diagnosis.strip_prefix("1:") {
            let Some((test, output)) = gone.split_once('\n') else { continue };
            (&mut refused.findings, gone.to_owned(), format!("{test}\n{}", cjin_report::bound_message(output)))
        } else {
            (&mut refused.messages, format!("{source}: {diagnosis}"), format!("{source}: {}", cjin_report::bound_message(diagnosis)))
        };
        let reasons = refused.pending.iter_mut().flat_map(|(_, reasons)| reasons);
        for line in lines.iter_mut().chain(reasons).filter(|line| **line == original) {
            line.clone_from(&bounded);
        }
    }
    for (source, detail) in &refused.faulted {
        let original = format!("{source}: {detail}");
        let bounded = format!("{source}: {}", cjin_report::bound_message(detail));
        for reason in refused.pending.iter_mut().flat_map(|(_, reasons)| reasons).filter(|reason| **reason == original) {
            reason.clone_from(&bounded);
        }
    }
}
