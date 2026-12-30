use crate::prove::Run;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn list_feedback(&mut self, configs: &[RunnerConfig], report: &mut Report) -> Vec<TestCase> {
        if configs.is_empty() {
            return Vec::new();
        }
        let world = self.world;
        let (tests, mut refused) = match cjin_discovery::discover_picked(
            configs, &world.config.runners, &|kind| world.runners.runner(kind), &|roots| world.runners.prebuild(roots),
            &|row| world.rows.current(row), self.missing, &|_| false,
        ) {
            Ok((tests, _, _, refused)) => {
                if let Err(error) = self.note_listing_drafts(configs, Ok(&refused)) {
                    report.add_finding(error.message().to_owned());
                }
                (tests, refused)
            }
            Err(reason) => {
                let _ = self.note_listing_drafts(configs, Err(&reason));
                (Vec::new(), cjin_discovery::Refused { fatal: Some(reason), ..Default::default() })
            }
        };
        crate::report_listing_faults::report_listing_faults(report, &refused);
        for line in std::mem::take(&mut refused.findings) {
            report.add_finding(line);
        }
        let temp = crate::temp_fault::temp_fault(&refused);
        self.unreadable_files.extend(refused.unreadable.drain(..));
        crate::strand_uncollected::strand_uncollected(
            &world.config.runners, &|row| world.rows.current(row), self.missing, &mut refused.uncollected,
        );
        let _ = crate::name_uncollected::name_uncollected(&refused.uncollected, &|_| false, false, &mut report.findings);
        self.uncollected_files.extend(refused.uncollected.drain(..).map(|file| file.path));
        let mut missing = Vec::new();
        for runner in configs {
            for root in &runner.roots {
                let source = cjin_cases::source_key(&runner.name, &root.path);
                if refused.visited.contains(&source) && !refused.failed.contains(&source)
                    && !refused.unkept_root(&source)
                    && !refused.faulted.iter().any(|(s, _)| *s == source)
                    && refused.stopped.as_ref().is_none_or(|(s, _, _)| *s != source) {
                    self.listed.entry(source).or_default();
                } else {
                    missing.push(source);
                }
            }
        }
        if let Some(((text, sources), met)) = temp.zip(refused.temp_met) {
            self.temp_fault.get_or_insert((text, met));
            missing.retain(|source| !sources.contains(source));
            refused.faulted.retain(|(source, _)| !sources.contains(source));
            self.skipped_listings.extend(sources.iter().cloned());
            self.temp_sources.extend(sources);
        }
        if !missing.is_empty() {
            let reason = refused.faulted.first().map(|(_, message)| message)
                .or(refused.fatal.as_ref()).or(refused.messages.first()).map(String::as_str)
                .or_else(|| cjin_discovery::unkept_lines(&refused).first().copied()).unwrap_or_default();
            let reason = match reason.as_bytes() {
                [b'0'..=b'9', b':', ..] => &reason[2..],
                _ => reason,
            };
            report.findings.push(format!("{}: test files there that declare no level and lie in no zone could not be named: {reason}",
                missing.join(", ")));
        }
        tests
    }
}
