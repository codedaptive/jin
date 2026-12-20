use super::*;

impl Observations for Memory {
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        match &self.3 {
            Some(build) => self.save_runs_made_with(runs, "", &[("cjin".into(), build.clone())]),
            None => self.save_runs_made_with(runs, "", &[]),
        }
    }
    fn save_runs_made_with(&self, runs: &[SavedRun], runner: &str, tools: &[Key]) -> Result<Vec<String>, String> {
        self.access("save_runs", false, |state| {
            let made = if runner.is_empty() { None } else { state.version(runner, tools) };
            let cjin = if runner.is_empty() {
                tools.iter().find(|(name, _)| name == "cjin").map(|(_, build)| build)
            } else {
                None
            };
            let mut ids = Vec::with_capacity(runs.len());
            let mut groups = Vec::new();
            for run in runs {
                state.seq += 1;
                let time = state.seq;
                let key = (run.test.into(), run.key.into());
                state.index.insert(key.clone(), (run.duration_ms, time));
                replaced::replaced(state.rows.get(&key).map(|rows| &rows[..]), run.rows, &mut groups);
                state.rows.insert(key.clone(), run.rows.to_vec().into());
                if let Some((name, hash, members)) = run.group {
                    let group = (name.into(), hash.into());
                    replaced::replaced(state.groups.get(&group).map(Vec::as_slice), members, &mut groups);
                    state.groups.insert(group, members.to_vec());
                }
                let id = time.to_string();
                let obs = Observation { id: id.clone(), outcome: run.outcome.into(), cjin: cjin.cloned() };
                state.runs.entry(key).or_default().push((obs, false, run.output.into(), made.clone()));
                ids.push(id);
            }
            let failed: Vec<&str> = runs.iter().filter(|run| {
                let Ok(skipped) = cjin_rows::skip(run.outcome, || Ok::<_, std::convert::Infallible>([run.output]));
                run.outcome != "pass" && !skipped
            }).map(|run| run.test).collect();
            for id in receipts::remove_standing_on(&mut state.receipts, &failed) {
                state.receipt_envs.remove(&id);
            }
            sweep::sweep(state, groups);
            Ok(ids)
        })
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.access("output_for", true, |state| Ok(state.runs.values().flatten().find(|(obs, ..)| obs.id == id).map(|r| r.2.clone())))
    }
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<Key, Observed>, String> {
        self.access("observations_of", true, |state| {
            Ok(Self::observations_where(state, Some(tests))?.into_iter()
                .map(|(key, rows)| (key, Observed::Read(rows))).collect())
        })
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.access("unsettled_among", true, |state| {
            let among = |test: &str| prefixes.iter().any(|prefix| test.starts_with(prefix.as_str()));
            Ok(state.runs.iter().filter(|((test, _), records)| {
                among(test) && records.iter().any(|(obs, forgotten, output, _)| {
                    let Ok(skipped) = cjin_rows::skip(&obs.outcome, || Ok::<_, std::convert::Infallible>([output]));
                    !forgotten && obs.outcome != "pass" && !skipped
                })
            }).map(|((test, _), _)| test.clone()).collect())
        })
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.access("forget_test", false, |state| {
            let mut count = 0;
            for key in keys {
                if let Some(records) = state.runs.get_mut(&(test.into(), key.clone())) {
                    for r in records {
                        r.1 = true;
                        count += 1;
                    }
                }
            }
            Ok(count)
        })
    }
}
