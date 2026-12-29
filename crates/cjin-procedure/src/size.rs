use crate::prove::{Decision, Run};
use crate::spare::listed_tests;
use crate::stored::stored;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Size {
    tests: usize,
    answered: usize,
    ms: i64,
    without: usize,
    unknown: BTreeSet<String>,
    by_file: BTreeMap<String, usize>,
}

impl Run<'_> {
    pub(crate) fn size(&self, report: &cjin_report::Report) -> Result<String, cjin_runner::RunFault> {
        let mut size = Size { answered: report.held, ..Size::default() };
        for (id, level) in &self.order {
            if let Some(source) = self.failed_for(id, level) {
                size.unknown.insert(format!("{source} (its listing failed)"));
            }
        }
        for ((id, level), stored) in &self.prepared {
            size.answered += stored.answered.len() + stored.spared.len();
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
        Ok(self.size_line(size, false, report.wide.as_deref()))
    }

    pub(crate) fn plan_size(&self, report: &cjin_report::Report, failed: &crate::failed_roots::FailedRoots) -> Result<String, cjin_runner::RunFault> {
        let world = self.world;
        let mut size = Size::default();
        let none = BTreeMap::new();
        for node @ (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(node) else { continue };
            let failed = failed.get(node).unwrap_or(&none);
            let stood_in = |pick: &str| crate::stood_in::stood_in(&world.config.runners, failed, &self.scope.answering, pick);
            size.unknown.extend(failed.keys().cloned());
            let mut tests: BTreeMap<String, Vec<String>> = BTreeMap::new();
            if let Some(all) = &picked.all {
                match self.current_tests(id, level, picked)? {
                    Some(known) => {
                        for test in known.into_iter().filter(|test| !stood_in(test)) {
                            tests.entry(test).or_insert_with(|| vec![all.clone()]);
                        }
                    }
                    None => {
                        size.unknown.insert(format!("{id} {level}"));
                    }
                }
            }
            let mut doubtful = BTreeSet::new();
            for (file, why) in picked.files.iter().chain(&picked.uncertain).filter(|(file, _)| !stood_in(file)) {
                let Some(known) = listed_tests(world, &self.scope, id, file, picked, self.ask.include_ignored)? else {
                    size.unknown.insert(file.clone());
                    continue;
                };
                for test in known {
                    if !picked.files.contains_key(file) && !tests.contains_key(&test) {
                        doubtful.insert(test.clone());
                    }
                    tests.entry(test).or_insert_with(|| why.clone());
                }
            }
            for (test, why) in picked.ids.iter().filter(|(test, _)| !stood_in(test)) {
                doubtful.remove(test);
                tests.entry(test.clone()).or_insert_with(|| why.clone());
            }
            if picked.all.is_some() {
                doubtful.clear();
            }
            let mut cases = Vec::new();
            let mut files = BTreeMap::new();
            for (test, why) in tests {
                let Some(case) = world.config.runners.iter().find_map(|runner| TestCase::parse(&test, runner)) else { continue };
                let file = crate::write::file_of(world, &test)?.unwrap_or_default();
                files.insert(test.clone(), file);
                cases.push((case, why));
            }
            let changed = self.scope.changed.get(&(id.clone(), level.clone())).cloned().unwrap_or_default();
            let mut judged = stored(world, &self.scope, id, level, &changed, cases, &files)?;
            crate::spare::spare(world, &mut judged, &doubtful, &changed.files)?;
            for ((case, why), ms) in judged.to_run.iter().zip(&judged.estimates) {
                size.tests += 1;
                match ms {
                    Some(ms) => size.ms += ms,
                    None => size.without += 1,
                }
                let file = files.get(&case.id).cloned().unwrap_or_default();
                for selecting in self.selecting(id, level, &file, why)? {
                    *size.by_file.entry(selecting).or_default() += 1;
                }
            }
        }
        Ok(self.size_line(size, true, report.wide.as_deref()))
    }

    fn size_line(&self, size: Size, plan: bool, wide: Option<&str>) -> String {
        let mut line = size.line(plan);
        if let Some(reason) = wide {
            line.push_str(&format!(" {reason}."));
        }
        if self.ask.full {
            line.push_str(&format!(" full run: {}.", self.ask.because));
        }
        line
    }

    fn current_tests(&self, id: &str, level: &str, picked: &crate::selection::Selection) -> Result<Option<BTreeSet<String>>, cjin_runner::RunFault> {
        let world = self.world;
        let current = |row: &cjin_rows::Row| world.rows.current(row);
        let mut known = BTreeSet::new();
        for runner in &world.config.runners {
            for root in runner.roots.iter().filter(|root| self.scope.overlaps(id, &root.path))
                .filter(|root| crate::failed_root::failed_root(runner, &root.path).is_none())
            {
                let sources: BTreeSet<String> = crate::cases::targets(&self.scope, id, runner, &root.path, picked).0.into_iter().collect();
                for source in sources {
                    let Some(inventory) = cjin_discovery::matching_listing(world.store, &cjin_cases::source_key(&runner.name, &source), &current)? else {
                        return Ok(None);
                    };
                    for test in inventory.tests.into_iter().chain(inventory.ignored.into_iter().filter(|_| self.ask.include_ignored)) {
                        let Some(file) = crate::owner_file::owner_file(world, &test)? else { continue };
                        if self.scope.owns(id, level, &file) || self.scope.owns_product(id, level, &file) {
                            known.insert(test);
                        }
                    }
                }
            }
        }
        Ok(Some(known))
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

impl Size {
    fn line(&self, plan: bool) -> String {
        let verb = if plan { "would run" } else { "runs" };
        let count = |n: usize| if n == 1 { "1 test".to_string() } else { format!("{n} tests") };
        if self.tests == 0 && self.unknown.is_empty() {
            return match self.answered {
                0 => format!("size: this proof {verb} no test."),
                all => format!("size: this proof counts {}{}; it runs none.", count(all), self.others()),
            };
        }
        let tests = count(self.tests);
        let time = match (self.tests - self.without, self.without) {
            (0, _) => "how long they take is not yet known: none has a stored duration".to_string(),
            (_, 0) => format!("about {} by their stored durations", time(self.ms)),
            (_, n) => format!("about {} by the stored durations of {} of them; how long the other {n} take is not yet known",
                time(self.ms), self.tests - n),
        };
        let mut line = if !self.unknown.is_empty() {
            let mut names: Vec<&str> = self.unknown.iter().map(String::as_str).collect();
            let more = cjin_cases::and_more(&names, 5).map_or_else(String::new, |m| format!(" {m}"));
            names.truncate(5);
            let why = if plan {
                format!("no current stored listing covers the tests of {} files or nodes ({}{more}), as --plan lists and builds \
                    nothing", self.unknown.len(), names.join(", "))
            } else {
                format!("the tests of {} listings are not counted ({}{more})", self.unknown.len(), names.join(", "))
            };
            let counted = if self.tests == 0 { String::new() } else { format!("; the listings name {tests} more, {time}") };
            let others = if self.answered == 0 { String::new() } else { format!("; besides, {}{}", count(self.answered), self.others()) };
            format!("size: how many tests this proof {verb} is not yet known: {why}{counted}{others}")
        } else if self.answered == 0 {
            format!("size: this proof {verb} {tests}, {time}")
        } else {
            format!("size: this proof counts {}{}, and {tests} to run, {time}", count(self.tests + self.answered), self.others())
        };
        let mut by_file: Vec<(&String, &usize)> = self.by_file.iter().collect();
        by_file.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        if !by_file.is_empty() {
            let top: Vec<String> = by_file.iter().take(10).map(|(f, n)| format!("{f} ({n})")).collect();
            line.push_str(&format!("; the changed files that selected the most: {}", top.join(", ")));
        }
        line.push('.');
        line
    }

    fn others(&self) -> String {
        format!(": {} answered (by stored results, receipts, or left alone)", self.answered)
    }
}

fn time(ms: i64) -> String {
    if ms < 60_000 { format!("{} s", (ms + 999) / 1000) } else { format!("{:.1} min", ms as f64 / 60_000.0) }
}
