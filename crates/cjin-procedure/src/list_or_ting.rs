use crate::prove::Run;
use crate::select::Selection;
use crate::ting_not_ready::ting_not_ready;
use crate::wide_reason::TING;
use cjin_cases::ToolFault;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn list_or_ting(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<(), String> {
        let Err(error) = self.list(selections, report) else { return Ok(()) };
        if crate::stopped::stopped(&error) {
            return Err(error);
        }
        let Err(ting) = self.check_placement() else { return Err(error) };
        let reason = ting.strip_prefix(TING).unwrap_or(&ting);
        let listing = (!error.starts_with("1:")).then(|| listing_fault(&error));
        if let Some((fault, _)) = &listing {
            report.add_fault(fault.clone());
        }
        if crate::stopped::stopped(reason) {
            let Some((fault, detail)) = listing else {
                report.findings.push(reason.to_owned());
                return Err(error);
            };
            let message = detail.strip_suffix(&fault.line()).unwrap_or(&detail).trim_end();
            if !message.is_empty() {
                report.findings.push(message.to_owned());
            }
            if crate::stop::Stop::of(reason) == Some(crate::stop::Stop::Bound) {
                return Err(format!("{ting}\n{}", fault.line()));
            }
            return Err(ting);
        }
        let not_ready = ting_not_ready();
        report.add_fault(not_ready.clone());
        let named = format!("Ting not ready, nothing run: {reason}");
        match listing {
            None => Err(format!("{error}\n{named}")),
            Some((_, detail)) => Err(format!("4:{named}\n{}\n{detail}", not_ready.line())),
        }
    }
}

fn listing_fault(error: &str) -> (ToolFault, String) {
    let detail = error.split_once(':')
        .filter(|(tag, _)| !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit()))
        .map_or(error, |(_, detail)| detail);
    match ToolFault::from_text(detail) {
        Some(fault) => (fault, detail.to_owned()),
        None => (ToolFault::internal(), format!("{detail}\n{}", ToolFault::internal().line())),
    }
}
