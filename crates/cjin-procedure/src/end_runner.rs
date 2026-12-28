use crate::failed_fault::failed_fault;
use crate::prove::Run;
use cjin_report::Report;
use cjin_runner::RunFault;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn end_runner(
        &mut self,
        outcome: Result<(), RunFault>,
        end: Option<&RunFault>,
        fatal_runners: BTreeSet<(String, String)>,
        report: &mut Report,
    ) -> Result<(), RunFault> {
        let met = |line: &str| fatal_runners.iter().any(|(fatal, _)| fatal == line);
        match outcome {
            Err(RunFault::Failed(line)) if end.is_none() && met(&line)
                && crate::ends_runner_only::ends_runner_only(&line) && !self.missing.unusable() => {
                self.ended_runners.extend(fatal_runners.into_iter().map(|(_, runner)| runner));
                let (fault, cause) = failed_fault(&line);
                report.add_fault(fault);
                if let Some(cause) = cause {
                    report.add_finding(cause);
                }
                Ok(())
            }
            other => other,
        }
    }
}
