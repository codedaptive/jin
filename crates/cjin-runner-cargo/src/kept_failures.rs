//! The failures a run reported are kept before anything that may fail after it (ruling 73).
use super::{build_level_rows, cargo_graph::{cargo_graph, Compilation}, Cargo, RunError, TestCase, TestRun};
use cjin_rows::Row;
use std::collections::BTreeSet;

impl Cargo<'_> {
    /// The failures libtest reported in `run` (the run of `cases`, by their names `names`, in package `root`), which
    /// also started the programs `new` Jin had not seen it start, when it reported any: each kept with what the
    /// programs were built from among what it is built from, taken before they are built again and learned. Building
    /// them again or learning them may then fail: the failures are kept all the same, and the next run learns the
    /// programs again. None when it reported no failure.
    pub(super) fn keep_failures(&self, run: &TestRun, cases: &[&TestCase], names: &[&str], root: &str, new: &BTreeSet<String>)
        -> Option<RunError> {
        let failures = cjin_outcome::cargo_failures(&run.output, names);
        if failures.iter().all(Option::is_none) {
            return None;
        }
        let mut run = run.clone();
        built_from(&mut run, root, self.program_inputs(new));
        if let (Ok(()), Some(store)) = (self.prepare(root, new), self.reads) {
            cases.iter().try_for_each(|item| new.iter().try_for_each(|program| store.learn_program(&item.id, program))).ok();
        }
        let each = run.duration_ms / cases.len().max(1) as i64;
        Some(RunError::Partial(failures.into_iter().map(|failed| failed.map(|(outcome, output)| TestRun {
            duration_ms: each, outcome, output, why: String::new(), ..run.clone()
        })).collect()))
    }

    /// What each of `programs` (`<package>/<kind>/<name>`) was built from: as its producer in this invocation's build
    /// says, with its traced build reads when they are stored; for a program this invocation did not build, the local
    /// packages its package links, every file of its package (none of it was compiled here) and its manifests.
    fn program_inputs(&self, programs: &BTreeSet<String>) -> Vec<Row> {
        let mut rows = Vec::new();
        for program in programs {
            let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
            let producer = outputs.files.values().find(|(_, p)| p.program.as_ref() == Some(program)).map(|(stamp, p)| (stamp.hash.clone(), p.clone()));
            drop(outputs);
            if let Some((hash, producer)) = producer {
                rows.extend(producer.rows(self, &hash).or_else(|_| producer.compiled(self)).unwrap_or_default());
                continue;
            }
            let Some(owner) = program.rsplitn(3, '/').nth(2) else { continue };
            rows.extend(cargo_graph(self, owner, Compilation::Product { dev: false }, None).map(|(graph, _)| graph).unwrap_or_default());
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
