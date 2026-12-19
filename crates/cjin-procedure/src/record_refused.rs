use crate::prove::Run;
use crate::cases::listing_fault;
use crate::unlisted::unlisted;
use cjin_cases::RunnerConfig;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn record_refused(&mut self, configs: &[RunnerConfig], refused: cjin_discovery::Refused, report: &mut Report) -> Result<(), String> {
        for (source, message) in &refused.faulted {
            listing_fault(report, source, message);
        }
        let stopped = refused.stopped.clone();
        self.remember_listings(configs, &refused)?;
        if let Some(fatal) = refused.fatal {
            if stopped.is_none() {
                return Err(fatal);
            }
            if let Some(finding) = fatal.strip_prefix("1:") {
                report.exit = 1;
                report.findings.push(finding.to_owned());
                report.not_run.push("Jin was told to stop; 1 run ended. Run the same command again to do the work.".into());
            } else {
                let fault = fatal.trim_start_matches("4:");
                report.add_fault(cjin_cases::ToolFault::from_text(fault).unwrap_or_else(cjin_cases::ToolFault::internal));
            }
        }
        let stopped_root = stopped.as_ref().map(|(source, _)| format!("{source}:"));
        for message in refused.messages {
            if stopped_root.as_ref().is_none_or(|root| !message.starts_with(root.as_str())) && !report.findings.contains(&message) {
                report.findings.push(message);
            }
        }
        self.failed.extend(refused.failed.iter().filter(|source| stopped.as_ref().is_none_or(|(root, _)| root != *source)).cloned());
        self.bounded.extend(refused.bounded.iter().cloned());
        report.findings.extend(refused.findings);
        self.unlisted.extend(unlisted(&refused.pending, &refused.bounded));
        report.pending.extend(refused.pending);
        if let Some((_, stop)) = stopped {
            return Err(stop);
        }
        Ok(())
    }
}
