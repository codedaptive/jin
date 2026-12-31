use crate::prove::Run;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn report_prepared(&mut self, report: &mut Report) {
        let answered = report.answered.len();
        for stored in std::mem::take(&mut self.prepared).into_values() {
            crate::name_unread::name_unread(&stored.unread, self.missing, report);
            report.answered.extend(stored.answered.into_iter().chain(stored.spared));
            report.left_out.extend(stored.left_out.into_iter().map(|(case, path)| (case.id, path)));
            report.pending.extend(stored.to_run);
        }
        report.first_stop(answered, report.ran.len());
    }
}
