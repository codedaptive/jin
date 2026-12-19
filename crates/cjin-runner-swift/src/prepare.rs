use crate::{PackageError, Swift};
use cjin_cases::TestCase;
use std::{collections::BTreeMap, sync::atomic::Ordering};

impl Swift<'_> {
    pub fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<(), String> {
        self.jobs.store(jobs.max(1), Ordering::Relaxed);
        let mut faults = Vec::new();
        let mut wanted = BTreeMap::new();
        for (case, _) in cases {
            let Some(runner) = self.ctx.config.runner(&case.runner).filter(|r| r.kind == "swift") else { continue };
            let package = match self.package(runner, &case.file()) {
                Ok(package) => package,
                Err(PackageError::LeftOut { .. }) => continue,
                Err(PackageError::Missing(text) | PackageError::Failed(text)) => {
                    if cjin_runner::at_bound(&text) || cjin_runner::ended_by_stop(&text) {
                        return Err(text);
                    }
                    if !faults.contains(&text) {
                        faults.push(text);
                    }
                    continue;
                }
            };
            wanted.insert(package.root.clone(), (runner.clone(), package));
        }
        for (runner, package) in wanted.values() {
            self.build(runner, package, "build-timeout")?;
        }
        report_faults(faults)
    }
}

fn report_faults(mut faults: Vec<String>) -> Result<(), String> {
    if faults.is_empty() {
        return Ok(());
    }
    faults.rotate_left(1);
    let messages: Vec<_> = faults.iter().map(|text| text.strip_prefix("4:").unwrap_or(text)).collect();
    Err(format!("4:{}", messages.join("\n")))
}
