//! The size of a proof, said before anything runs (ruling 48).
use crate::prove::{Decision, Run};
use crate::spare::listed_tests;
use std::collections::{BTreeMap, BTreeSet};

/// What a proof would run: how many tests, the milliseconds stored durations give and how many have none, the test
/// files whose count no stored listing gives, and how many tests each changed file selected.
#[derive(Default)]
struct Size {
    tests: usize,
    ms: i64,
    without: usize,
    unknown: BTreeSet<String>,
    by_file: BTreeMap<String, usize>,
}

impl Run<'_> {
    /// The size of what this proof runs, from the tests each picked level judged it must run: how many, the time
    /// their stored durations give, and the changed files that selected the most, largest first.
    pub(crate) fn size(&self) -> Result<String, String> {
        let mut size = Size::default();
        for ((id, level), stored) in &self.prepared {
            let files = self.files_of();
            for ((case, why), ms) in stored.to_run.iter().zip(&stored.estimates) {
                size.tests += 1;
                match ms {
                    Some(ms) => size.ms += ms,
                    None => size.without += 1,
                }
                let file = files.get(case.id.as_str()).copied().unwrap_or_default();
                for selecting in self.selecting(id, level, file, why)? {
                    *size.by_file.entry(selecting).or_default() += 1;
                }
            }
        }
        Ok(size.line(false))
    }

    /// The same said with `--plan`, from what is known without listing or building: the tests the stored listings
    /// name in each picked file (every test of the node, for a full run), and the files no stored listing names a
    /// test of, whose count is not yet known.
    pub(crate) fn plan_size(&self) -> Result<String, String> {
        let world = self.world;
        let mut size = Size::default();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let mut files: Vec<(String, Vec<String>)> = picked.files.iter().chain(&picked.uncertain).map(|(f, w)| (f.clone(), w.clone())).collect();
            if let Some(all) = &picked.all {
                let owned = self.scope.declared.keys().filter(|f| self.scope.owns(id, level, f));
                files.extend(owned.map(|f| (f.clone(), vec![all.clone()])));
            }
            let mut tests: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for (file, why) in files {
                let Some(known) = listed_tests(world, &self.scope, id, &file)? else {
                    size.unknown.insert(file);
                    continue;
                };
                for test in known {
                    tests.entry(test).or_insert_with(|| why.clone());
                }
            }
            for (test, why) in &picked.ids {
                tests.entry(test.clone()).or_insert_with(|| why.clone());
            }
            let ids: Vec<String> = tests.keys().cloned().collect();
            let durations = world.store.registrations_of(&ids)?.duration_ms;
            for (test, why) in &tests {
                size.tests += 1;
                match durations.get(test) {
                    Some(ms) => size.ms += ms,
                    None => size.without += 1,
                }
                let file = crate::write::file_of(world, test)?.unwrap_or_default();
                for selecting in self.selecting(id, level, &file, why)? {
                    *size.by_file.entry(selecting).or_default() += 1;
                }
            }
        }
        Ok(size.line(true))
    }

    /// The changed files that selected a test of `file` in node `id` at `level`, from why it was picked: the file
    /// itself when it is new or changed, each changed file Ting says reaches it, the file an earlier run saw it read,
    /// the changed files of a zone it reaches; a full run selects every test.
    fn selecting(&self, id: &str, level: &str, file: &str, why: &[String]) -> Result<BTreeSet<String>, String> {
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let mut out = BTreeSet::new();
        for reason in why {
            if reason.starts_with("full run") {
                out.insert("the full run".to_string());
            } else if reason == "new or changed test file" || reason == "changed" {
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

impl Size {
    /// The line: how many tests, the time stored durations give (and how many have none), the files whose count is
    /// not yet known, and the ten changed files that selected the most tests, largest first.
    fn line(&self, plan: bool) -> String {
        let verb = if plan { "would run" } else { "runs" };
        if self.tests == 0 && self.unknown.is_empty() {
            return format!("size: this proof {verb} no test.");
        }
        let tests = if self.tests == 1 { "1 test".to_string() } else { format!("{} tests", self.tests) };
        let mut line = format!("size: this proof {verb} {tests}, about {} by their stored durations", time(self.ms));
        if self.without > 0 {
            line.push_str(&format!(" ({} of them have no stored duration and are not counted)", self.without));
        }
        if !self.unknown.is_empty() {
            let names: Vec<&str> = self.unknown.iter().take(5).map(String::as_str).collect();
            let more = if self.unknown.len() > 5 { format!(" and {} more", self.unknown.len() - 5) } else { String::new() };
            line.push_str(&format!(", and the tests of {} files no stored listing names ({}{more}): their count is not yet \
                known, as --plan lists and builds nothing", self.unknown.len(), names.join(", ")));
        }
        let mut by_file: Vec<(&String, &usize)> = self.by_file.iter().collect();
        by_file.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        if !by_file.is_empty() {
            let top: Vec<String> = by_file.iter().take(10).map(|(f, n)| format!("{f} ({n})")).collect();
            line.push_str(&format!("; the changed files that selected the most: {}", top.join(", ")));
        }
        line.push('.');
        line
    }
}

/// `ms` as seconds under a minute, else as minutes.
fn time(ms: i64) -> String {
    if ms < 60_000 { format!("{} s", (ms + 999) / 1000) } else { format!("{:.1} min", ms as f64 / 60_000.0) }
}
