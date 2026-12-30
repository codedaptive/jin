use crate::judged::Judged;
use crate::prove::Run;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[path = "plan_size.rs"]
mod plan_size;
#[path = "size_line.rs"]
mod size_line;
#[cfg(test)]
#[path = "size_tests.rs"]
mod tests;

#[derive(Default)]
struct Size {
    tests: usize,
    answered: usize,
    ms: i64,
    without: usize,
    unknown: BTreeSet<String>,
    by_file: BTreeMap<String, usize>,
    roots: BTreeMap<String, String>,
    files: BTreeMap<String, String>,
    own: HashMap<String, Option<i64>>,
}

impl Size {
    fn record(&mut self, test: &str, file: Option<&str>, own: Option<i64>) {
        self.own.insert(test.to_owned(), own);
        if let Some(file) = file {
            self.files.insert(test.to_owned(), file.to_owned());
        }
    }

    fn account(&mut self, estimates: HashMap<(String, String), i64>) {
        self.tests = self.own.len();
        self.ms = self.own.values().flatten().chain(estimates.values()).copied().fold(0, i64::saturating_add);
        self.without = self.own.iter().filter(|(id, ms)| {
            ms.is_none() && !self.roots.get(*id).zip(self.files.get(*id))
                .is_some_and(|(source, file)| estimates.contains_key(&(source.clone(), file.clone())))
        }).count();
    }
}

impl Run<'_> {
    pub(crate) fn size(&self, report: &cjin_report::Report) -> Result<String, cjin_runner::RunFault> {
        let mut size = Size { answered: report.held, ..Size::default() };
        for (id, level) in &self.order {
            if let Some(source) = self.failed_for(id, level) {
                size.unknown.insert(format!("{source} (its listing failed)"));
            }
        }
        let files = self.files_of();
        for (node, judged) in &self.prepared {
            size.answered += judged.answered.len() + judged.spared.len();
            self.add_size(&mut size, node, judged, |test| files.get(test).copied())?;
        }
        self.size_line(size, false, report.wide.as_deref())
    }

    fn add_size<'a>(
        &self, size: &mut Size, (id, level): &(String, String), judged: &Judged, file_of: impl Fn(&str) -> Option<&'a str>,
    ) -> Result<(), cjin_runner::RunFault> {
        size.roots.extend(crate::launch_roots::launch_roots(self.world.config, &judged.to_run));
        for ((case, why), ms) in judged.to_run.iter().zip(&judged.estimates) {
            let file = file_of(&case.id);
            size.record(&case.id, file, *ms);
            for selecting in self.selecting(id, level, file.unwrap_or_default(), why)? {
                *size.by_file.entry(selecting).or_default() += 1;
            }
        }
        Ok(())
    }

    fn size_line(&self, mut size: Size, plan: bool, wide: Option<&str>) -> Result<String, cjin_runner::RunFault> {
        let world = self.world;
        size.account(crate::file_estimates::file_estimates(&size.roots, &size.files, |keys| world.store.file_times_of(keys))?);
        let mut line = size.line(plan);
        if let Some(reason) = wide {
            line.push_str(&format!(" {reason}."));
        }
        if self.ask.full {
            line.push_str(&format!(" full run: {}.", self.ask.because));
        }
        Ok(line)
    }

    fn selecting(&self, id: &str, level: &str, file: &str, why: &[String]) -> Result<BTreeSet<String>, cjin_runner::RunFault> {
        if self.scope.no_ting {
            return Ok(BTreeSet::new());
        }
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let mut out = BTreeSet::new();
        for reason in why {
            if reason.starts_with("full run") {
                out.insert("the full run".to_string());
            } else if reason == crate::changed_test_file::CHANGED_TEST_FILE || reason == "changed" {
                out.insert(file.to_string());
            } else if reason.starts_with("reached") {
                out.extend(self.scope.reaching(self.world, &changed.files, file)?);
            } else if let Some(read) = reason.strip_prefix("an earlier run read ") {
                out.insert(read.to_string());
            } else if let Some(zone) = reason.strip_prefix("reaches ").and_then(|r| r.split(", which changed").next()) {
                out.extend(changed.files.iter().filter(|f| self.scope.zone_of(f).as_deref() == Some(zone)).cloned());
            }
        }
        Ok(out)
    }
}
