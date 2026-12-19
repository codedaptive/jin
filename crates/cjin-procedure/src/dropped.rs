use crate::prove::Run;
use crate::scope::Changed;
use crate::select::Selection;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

type Missing<'a> = Vec<(&'a str, &'a [String])>;

#[derive(Default)]
pub(crate) struct Dropped {
    pub cases: Vec<(TestCase, Vec<String>)>,
    pub lines: Vec<String>,
    pub ids: BTreeSet<String>,
}

pub(crate) enum Cause<'a> {
    Listing(&'a str),
    Absent(&'a str),
    Run(&'a str),
}

impl Dropped {
    pub(crate) fn record(&mut self, cause: Cause<'_>, missing: Missing<'_>, replacements: BTreeMap<String, &TestCase>,
        chosen: &mut BTreeMap<String, usize>) {
        let names = replacements.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
        let (diagnosis, reason, absent) = match cause {
            Cause::Listing(file) => (format!("no listing names it now, though its file {file} is there and did not change"), "which no listing names now", false),
            Cause::Absent(file) => (format!("no listing names it now, and its file {file} is not in this tree"), "which no listing names now", true),
            Cause::Run(file) => (format!("the run of its file {file} collected no test by that id"), "which its run did not collect", false),
        };
        let result = if absent {
            "nothing runs in its place".to_string()
        } else if names.is_empty() {
            "its file lists no test without a stored result, so nothing runs in its place".to_string()
        } else {
            format!("picked in its place: {names}")
        };
        let mut reasons = Vec::new();
        for (test, why) in missing {
            self.ids.insert(test.to_string());
            self.lines.push(format!(
                "{test} was picked ({}), but {diagnosis}: it is dropped from the picks; {result}.",
                why.join(", ")
            ));
            reasons.push(format!("in place of {test}, {reason}"));
            reasons.extend_from_slice(why);
        }
        for (id, case) in replacements {
            let index = chosen.entry(id).or_insert_with(|| {
                self.cases.push((case.clone(), Vec::new()));
                self.cases.len() - 1
            });
            self.cases[*index].1.extend_from_slice(&reasons);
        }
    }
}

impl Run<'_> {
    pub(crate) fn dropped(&self, id: &str, level: &str, picked: &Selection, changed: &Changed, have: &BTreeSet<String>)
        -> Result<Dropped, String> {
        let mut dropped = Dropped::default();
        let mut chosen = BTreeMap::new();
        let mut absent: BTreeMap<String, Missing<'_>> = BTreeMap::new();
        for (test, (file, why)) in &picked.absent {
            absent.entry(file.clone()).or_default().push((test, why));
        }
        for (file, missing) in absent {
            dropped.record(Cause::Absent(&file), missing, BTreeMap::new(), &mut chosen);
        }
        if picked.all.is_some() || picked.ids.is_empty() {
            return Ok(dropped);
        }
        for (file, missing) in self.missing_by_file(picked, changed, have)? {
            dropped.record(Cause::Listing(&file), missing, self.replacements(id, level, &file, have)?, &mut chosen);
        }
        Ok(dropped)
    }

    fn missing_by_file<'a>(&self, picked: &'a Selection, changed: &Changed, have: &BTreeSet<String>)
        -> Result<BTreeMap<String, Missing<'a>>, String> {
        let mut listed: BTreeSet<_> = have.iter().collect();
        listed.extend(self.listed.values().flatten().map(|l| &l.case.id));
        let mut files: BTreeMap<String, Missing<'a>> = BTreeMap::new();
        for (test, why) in &picked.ids {
            if (!self.ask.include_ignored && self.ignored.contains(test)) || listed.contains(test) || why.iter().any(|w| w.starts_with(crate::failing::STORED)) {
                continue;
            }
            let Some(file) = crate::write::file_of(self.world, test)? else { continue };
            if self.unchanged(test, &file, changed, picked) {
                files.entry(file).or_default().push((test, why));
            }
        }
        Ok(files)
    }

    fn unchanged(&self, test: &str, file: &str, changed: &Changed, picked: &Selection) -> bool {
        if let Some(folder) = file.strip_suffix('/') {
            let Some(case) = self.world.config.runners.iter().find_map(|r| TestCase::parse(test, r)) else { return false };
            let folder = [folder.to_string()];
            let present = crate::file_present::file_present(&self.scope.states, self.world.rows, file) == Some(true);
            let moved = changed.files.iter().chain(picked.files.keys()).any(|f| self.target_contains(&case, &folder, f));
            return present && !moved;
        }
        self.scope.states.file(file) != cjin_rows::ABSENT && !changed.files.iter().any(|f| f == file) && !picked.files.contains_key(file)
    }
}
