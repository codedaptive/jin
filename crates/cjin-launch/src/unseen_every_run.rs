use cjin_cases::TestCase;
use cjin_report::Report;
use crate::outcome::Left;

impl Left {
    pub(super) fn unseen_every_run(case: &TestCase, programs: &[String], report: &mut Report) {
        let names: Vec<_> = programs.iter().map(|program| program.rsplit('/').next().unwrap_or(program)).collect();
        let message = format!(
            "{}: each of its runs started a program Jin had not seen ({}), even after rebuilding it under the tracer and \
             running the test again; its reads cannot be told. Make the test start the programs it builds the same way \
             on every run.", case.id, names.join(", ")
        );
        report.pending.push((case.clone(), vec![message.clone()]));
        Self::finding(report, message);
    }
}
