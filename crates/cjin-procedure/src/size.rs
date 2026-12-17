//! The size of a proof, said before anything runs (ruling 48).
use crate::prove::{Decision, Run};
use crate::spare::listed_tests;
use crate::stored::stored;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

/// What a proof would run: how many tests, the milliseconds stored durations give and how many have none, the test
/// files whose count no stored listing gives, and how many tests each changed file selected; and of the same proof's
/// tests, how many are answered (by stored results, receipts, or left alone) and how many a refusal holds back.
#[derive(Default)]
struct Size {
    tests: usize,
    answered: usize,
    held: usize,
    ms: i64,
    without: usize,
    unknown: BTreeSet<String>,
    by_file: BTreeMap<String, usize>,
}

impl Run<'_> {
    /// The size of what this proof runs, from the tests each picked level judged it must run: how many, the time
    /// their stored durations give, and the changed files that selected the most, largest first; counted against all
    /// the tests of the proof, those answered (`by_receipt` of them by receipts) and held back included, so that each
    /// call of a bounded proof says the same total (ruling 93).
    pub(crate) fn size(&self, by_receipt: usize) -> Result<String, String> {
        let mut size = Size { answered: by_receipt, ..Size::default() };
        for (id, level) in &self.order {
            if let Some(source) = self.failed_for(id, level) {
                size.unknown.insert(format!("{source} (its listing failed)"));
            }
        }
        for ((id, level), stored) in &self.prepared {
            size.answered += stored.answered.len() + stored.spared.len();
            size.held += stored.held.len();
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

    /// The same said with `--plan`, from what is known without listing or building: the tests the current stored
    /// listings name in each picked file (for a full run, every test of the node and level they name, product files
    /// included), less those a stored result answers; and the files, or with a full run the nodes, no current stored
    /// listing covers, whose count is not yet known. A test in one of `refused` (files a proof refuses until they declare
    /// their level) is never counted.
    pub(crate) fn plan_size(&self, refused: &BTreeSet<String>) -> Result<String, String> {
        let world = self.world;
        let mut size = Size::default();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let mut tests: BTreeMap<String, Vec<String>> = BTreeMap::new();
            if let Some(all) = &picked.all {
                match self.current_tests(id, level, picked)? {
                    Some(known) => {
                        for test in known {
                            tests.entry(test).or_insert_with(|| vec![all.clone()]);
                        }
                    }
                    None => {
                        size.unknown.insert(format!("{id} {level}"));
                    }
                }
            }
            let mut doubtful = BTreeSet::new();
            for (file, why) in picked.files.iter().chain(&picked.uncertain).filter(|(file, _)| !refused.contains(*file)) {
                let Some(known) = listed_tests(world, &self.scope, id, file, picked)? else {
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
            for (test, why) in &picked.ids {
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
                if refused.contains(&file) {
                    continue;
                }
                files.insert(test.clone(), file);
                cases.push((case, why));
            }
            let changed = self.scope.changed.get(&(id.clone(), level.clone())).cloned().unwrap_or_default();
            let mut judged = stored(world, &self.scope, id, level, &changed, cases, &files, false)?;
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
        Ok(size.line(true))
    }

    /// Every test of node `id` at `level` the current stored listings name: every source the run would list for each
    /// runner root sharing files with the node (`cases::targets`) needs a current one; None when one has none, so the
    /// count is not yet known.
    fn current_tests(&self, id: &str, level: &str, picked: &crate::select::Selection) -> Result<Option<BTreeSet<String>>, String> {
        let world = self.world;
        let current = |row: &cjin_rows::Row| world.rows.current(row);
        let mut known = BTreeSet::new();
        for runner in &world.config.runners {
            for root in runner.roots.iter().filter(|root| self.scope.overlaps(id, &root.path)) {
                let sources: BTreeSet<String> = crate::cases::targets(&self.scope, id, runner, &root.path, picked).into_iter().collect();
                for source in sources {
                    let Some(inventory) = cjin_discovery::matching_inventory(world.store, &format!("{}:{source}", runner.name), &current)? else {
                        return Ok(None);
                    };
                    for test in inventory.tests {
                        let Some(file) = crate::write::owner_file(world, &self.scope, &test)? else { continue };
                        if self.scope.owns(id, level, &file) || self.scope.owns_product(id, level, &file) {
                            known.insert(test);
                        }
                    }
                }
            }
        }
        Ok(Some(known))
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
    /// The line: how many tests, the time stored durations give, the files whose count is not yet known, and the ten
    /// changed files that selected the most tests, largest first. A count or a time not known is said to be not yet
    /// known, never 0 (ruling 68).
    fn line(&self, plan: bool) -> String {
        let verb = if plan { "would run" } else { "runs" };
        let count = |n: usize| if n == 1 { "1 test".to_string() } else { format!("{n} tests") };
        if self.tests == 0 && self.unknown.is_empty() {
            return match self.answered + self.held {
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
            let names: Vec<&str> = self.unknown.iter().take(5).map(String::as_str).collect();
            let more = if self.unknown.len() > 5 { format!(" and {} more", self.unknown.len() - 5) } else { String::new() };
            let why = if plan {
                format!("no current stored listing covers the tests of {} files or nodes ({}{more}), as --plan lists and builds \
                    nothing", self.unknown.len(), names.join(", "))
            } else {
                format!("the tests of {} listings are not counted ({}{more})", self.unknown.len(), names.join(", "))
            };
            let counted = if self.tests == 0 { String::new() } else { format!("; the listings name {tests} more, {time}") };
            let others = if self.answered + self.held == 0 { String::new() } else { format!("; besides, {}{}", count(self.answered + self.held), self.others()) };
            format!("size: how many tests this proof {verb} is not yet known: {why}{counted}{others}")
        } else if self.answered + self.held == 0 {
            format!("size: this proof {verb} {tests}, {time}")
        } else {
            format!("size: this proof counts {}{}, and {tests} to run, {time}", count(self.tests + self.answered + self.held), self.others())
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

    /// What of the proof's tests is not run: `: <n> answered` (by stored results, receipts, or left alone as ruling 39
    /// allows) and `, <n> held back by a refusal`.
    fn others(&self) -> String {
        let mut said = format!(": {} answered (by stored results, receipts, or left alone)", self.answered);
        if self.held > 0 {
            said.push_str(&format!(", {} held back by a refusal", self.held));
        }
        said
    }
}

/// `ms` as seconds under a minute, else as minutes.
fn time(ms: i64) -> String {
    if ms < 60_000 { format!("{} s", (ms + 999) / 1000) } else { format!("{:.1} min", ms as f64 / 60_000.0) }
}
