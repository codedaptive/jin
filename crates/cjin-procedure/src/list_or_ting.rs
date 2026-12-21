use crate::prove::Run;
use crate::select::Selection;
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
        if crate::stopped::stopped(reason) {
            return Err(error);
        }
        let not_ready = ToolFault::new("ting-not-ready", "the same command once ready");
        let named = format!("Ting not ready, nothing run: {reason}");
        report.add_fault(not_ready.clone());
        if let Some(build) = error.strip_prefix("1:") {
            return Err(format!("1:{build}\n{named}"));
        }
        let detail = error.split_once(':')
            .filter(|(tag, _)| !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit()))
            .map_or(error.as_str(), |(_, detail)| detail);
        let (listing, detail) = match ToolFault::from_text(detail) {
            Some(fault) => (fault, detail.to_owned()),
            None => (ToolFault::internal(), format!("{detail}\n{}", ToolFault::internal().line())),
        };
        report.add_fault(listing);
        Err(format!("4:{detail}\n{named}\n{}", not_ready.line()))
    }
}
