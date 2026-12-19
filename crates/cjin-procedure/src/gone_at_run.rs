use crate::dropped::{Cause, Dropped};
use crate::prove::Run;
use crate::scope::Changed;
use cjin_cases::TestCase;
use cjin_report::{Answer, Report};
use std::collections::{BTreeMap, BTreeSet};

type Picks = [(TestCase, Vec<String>)];
type Gone = (BTreeSet<String>, Vec<(TestCase, String)>, Vec<(TestCase, Answer)>);

fn missing<'a>(cases: &'a Picks, ran: usize, pending: usize, read: &[(TestCase, String)], report: &Report)
    -> Vec<&'a (TestCase, Vec<String>)> {
    let accounted: BTreeSet<_> = report.ran[ran..].iter().map(|r| &r.case.id)
        .chain(report.pending[pending..].iter().map(|(case, _)| &case.id))
        .chain(read.iter().map(|(case, _)| &case.id)).collect();
    cases.iter().filter(|(case, _)| !accounted.contains(&case.id)).collect()
}

impl Run<'_> {
    fn latest_answer(&self, test: &String) -> Result<Option<Answer>, String> {
        let store = self.world.store;
        let ids = std::slice::from_ref(test);
        let Some(key) = store.latest_keys(ids)?.remove(test) else { return Ok(None) };
        let observations = store.observations_of(ids)?;
        let seen = observations.get(&(test.clone(), key)).into_iter().flatten();
        crate::stored_answer::stored_answer(seen, |id| store.output_for(id))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn gone_at_run(&mut self, id: &str, level: &str, to_run: &Picks, ran: usize, pending: usize,
        read: &[(TestCase, String)], files: &BTreeMap<String, String>, changed: &Changed, report: &mut Report) -> Result<Gone, String> {
        let gone = missing(to_run, ran, pending, read, report);
        if gone.is_empty() {
            return Ok(Gone::default());
        }
        let have = to_run.iter().map(|(case, _)| case.id.clone()).chain(report.ran.iter().map(|r| r.case.id.clone())).collect();
        let mut by_file = BTreeMap::new();
        let mut answers = Vec::new();
        for (case, why) in gone {
            if why.iter().any(|reason| reason.starts_with(crate::failing::STORED)) {
                match self.latest_answer(&case.id)? {
                    Some(answer) => answers.push((case.clone(), answer)),
                    None => report.pending.push((case.clone(), why.clone())),
                }
                continue;
            }
            let file = match files.get(&case.id) {
                Some(file) => file.clone(),
                None => {
                    let kind = self.world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
                    self.world.runners.runner(kind).file_of(case)?
                }
            };
            by_file.entry(file).or_insert_with(Vec::new).push((case.id.as_str(), why.as_slice()));
        }
        let mut dropped = Dropped::default();
        let mut chosen = BTreeMap::new();
        for (file, absent) in by_file {
            dropped.record(Cause::Run(&file), absent, self.replacements(id, level, &file, &have)?, &mut chosen);
        }
        report.findings.extend(dropped.lines);
        if dropped.cases.is_empty() {
            return Ok((dropped.ids, Vec::new(), answers));
        }
        let stored = crate::stored::stored(self.world, &self.scope, id, level, changed, dropped.cases, files, true)?;
        let (ran, pending) = (report.ran.len(), report.pending.len());
        let read = self.run_files(&stored.to_run, &stored.estimates, stored.candidates, &stored.claims, report)?;
        dropped.ids.extend(missing(&stored.to_run, ran, pending, &read, report).into_iter().map(|(case, _)| case.id.clone()));
        Ok((dropped.ids, read, answers))
    }
}
