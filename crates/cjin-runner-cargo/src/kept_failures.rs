use super::{build_level_rows, cargo_graph::{cargo_graph, Compilation}, Cargo, RunError, TestCase, TestRun};
use super::{home::Home, program_owner::program_owner};
use cjin_rows::Row;
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn keep_failures(&self, run: &TestRun, cases: &[&TestCase], names: &[&str], root: &str, new: &BTreeSet<String>)
        -> Option<RunError> {
        let failures = cjin_outcome::cargo_failures(&run.output, names);
        if failures.iter().all(Option::is_none) {
            return None;
        }
        let mut run = run.clone();
        let preparation = self.learn_inputs(&mut run, cases, root, new);
        let kept = Self::reported(&run, failures);
        Some(match preparation {
            Err(RunError::Bounded { message, .. }) => RunError::Bounded { message, kept },
            Err(error) => error,
            Ok(()) => RunError::Partial(kept),
        })
    }

    pub(super) fn reported(run: &TestRun, verdicts: Vec<Option<(String, String)>>) -> Vec<Option<TestRun>> {
        let each = run.duration_ms / verdicts.len().max(1) as i64;
        verdicts.into_iter().map(|verdict| verdict.map(|(outcome, output)| TestRun {
            reason: Some(cjin_runner::Reason::Reported), duration_ms: each, outcome, output, why: String::new(), ..run.clone()
        })).collect()
    }

    pub(super) fn learn_inputs(&self, run: &mut TestRun, cases: &[&TestCase], root: &str, new: &BTreeSet<String>) -> Result<(), RunError> {
        built_from(run, root, self.program_inputs(new));
        if let Err(error) = self.prepare(root, new) {
            let reason = match error {
                RunError::Pending { message, .. } | RunError::Fatal(message) => message,
                other => return Err(other),
            };
            let programs = new.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!("could not prepare {programs}: {reason}"));
            return Ok(());
        }
        if let Some(store) = self.reads {
            for item in cases { self.store.learn(store, &item.id, new); }
        }
        Ok(())
    }

    fn program_inputs(&self, programs: &BTreeSet<String>) -> Vec<Row> {
        let mut rows = Vec::new();
        for program in programs {
            let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
            let producer = outputs.files.values().find(|(_, p)| p.program.as_ref() == Some(program)).map(|(stamp, p)| (stamp.hash.clone(), p.clone()));
            drop(outputs);
            if let Some((hash, producer)) = producer {
                if let Ok(inputs) = producer.rows(self, &hash).or_else(|_| producer.compiled(self)) {
                    rows.extend(inputs);
                    continue;
                }
            }
            let Some(owner) = program_owner(program) else { continue };
            let meta = match self.home_of(owner) {
                Ok(Home::Root) => self.workspace_meta(owner),
                Ok(Home::Built { root, .. }) => self.workspace_meta(&root),
                Ok(Home::Unknown) | Err(_) => continue,
            };
            rows.extend(meta
                .and_then(|meta| cargo_graph(self, &meta, owner, Compilation::Product { dev: false }, None))
                .map(|(graph, _)| graph).unwrap_or_default());
            rows.extend(build_level_rows(&self.ctx, owner));
        }
        rows
    }
}

/// `run` (a run in package `root`) with `rows` among what it is built from: its group's members and the group's row.
fn built_from(run: &mut TestRun, root: &str, rows: Vec<Row>) {
    if rows.is_empty() {
        return;
    }
    let (name, mut members) = run.group.take().map(|(name, _, members)| (name, members))
        .unwrap_or_else(|| (cjin_rows::build_group(&format!("cargo:{root}")), Vec::new()));
    members.extend(rows);
    members.sort();
    members.dedup();
    let row = cjin_rows::group_row(&name, &members);
    run.rows.retain(|r| !(r.kind == row.kind && r.name == name));
    run.rows.push(row.clone());
    run.rows.sort();
    run.group = Some((name, row.hash, members));
}
