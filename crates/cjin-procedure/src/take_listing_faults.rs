use crate::prove::Run;
use cjin_discovery::Refused;
use cjin_report::Report;
use cjin_rows::Row;

impl Run<'_> {
    pub(crate) fn take_listing_faults(&mut self, refused: &mut Refused, report: &mut Report) {
        let world = self.world;
        crate::report_listing_faults::report_listing_faults(report, refused);
        crate::strand_uncollected::strand_uncollected(
            &world.config.runners, &|row: &Row| world.rows.current(row), self.missing, &mut refused.uncollected,
        );
        if !refused.tracer_faulted.is_empty() {
            report.add_slower_path(cjin_report::SlowerReason::Untraced, self.bound.now());
        }
        if let Some(((text, sources), met)) = crate::temp_fault::temp_fault(refused).zip(refused.temp_met) {
            self.temp_fault.get_or_insert((text, met));
            self.temp_sources.extend(sources);
        }
        let mut lines = Vec::new();
        for (source, message) in &refused.faulted {
            if self.temp_sources.contains(source) {
                continue;
            }
            report.add_fault(cjin_cases::ToolFault::from_text(message).unwrap_or_else(cjin_cases::ToolFault::internal));
            lines.push(format!("{source}: {message}"));
        }
        if !lines.is_empty() {
            report.refusal = Some(report.refusal.take().into_iter().chain(lines).collect::<Vec<_>>().join("\n"));
        }
    }
}
