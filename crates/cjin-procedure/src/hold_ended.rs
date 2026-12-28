use crate::prove::Run;
use cjin_cases::TestCase;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn hold_ended(
        &self,
        to_run: &[(TestCase, Vec<String>)],
        durations: &[Option<i64>],
        report: &mut Report,
    ) -> (Vec<(TestCase, Vec<String>)>, Vec<Option<i64>>) {
        to_run.iter().cloned().zip(durations.iter().copied())
            .filter_map(|(entry, duration)| {
                if self.ended_runners.contains(&entry.0.runner) {
                    report.pending.push(entry);
                    report.remaining = report.pending.len();
                    return None;
                }
                Some((entry, duration))
            }).unzip()
    }
}
