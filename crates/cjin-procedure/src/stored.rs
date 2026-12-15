//! Answering picked tests from their stored results, reading only their history (rulings 5, 6, 8 and 32).
use crate::answer_of;
use crate::scope::{within, Changed, Scope};
use crate::World;
use cjin_cases::{TestCase, TestKind};
use cjin_nodes::ROOT;
use cjin_report::Answer;
use cjin_rows::{Row, LIST, NODE, STAT, WT};
use cjin_store::{groups_for, CARGO_EVIDENCE};
use std::collections::{BTreeMap, BTreeSet};

/// The picked tests split into those a stored result answers, those held by a refusal whose inputs are unchanged,
/// and those that must run (each with why it was picked and its estimated milliseconds); the rows each test that runs
/// adds to its registration, so its result says the code it was recorded at; and one line per test that read files
/// outside its zone.
pub(crate) struct Stored {
    pub answered: Vec<(TestCase, Answer)>,
    pub held: Vec<(TestCase, Vec<String>)>,
    pub to_run: Vec<(TestCase, Vec<String>)>,
    pub estimates: Vec<i64>,
    /// The rows of the registrations that answered, by test.
    pub rows: Vec<(String, Vec<Row>)>,
    /// The files whose cases ran apart last time, from the newest registrations of the tests to run.
    pub candidates: BTreeSet<String>,
    /// The rows each test that runs adds to what it reads: the changed files that reach it at their content now
    /// (ruling 32) and, above the zones, the code of each zone it reaches (ruling 8).
    pub claims: BTreeMap<String, Vec<Row>>,
    pub foreign: Vec<String>,
}

/// One picked test of node `id` at `level`, with its file, judged against its stored results. A stored result answers
/// only when every row of one of its registrations still holds, every such registration judged together, where:
/// a read outside the test's zone (for a test of a zone) never makes it stale and is reported (ruling 5); a test
/// Ting reaches from the changed files was recorded at the current content of each of them that reaches it (ruling
/// 32); a test above the zones that reaches a changed zone was recorded at that zone's code (ruling 8). A cargo
/// registration from before build inputs were traced answers for nothing. A refusal whose inputs changed is retired.
pub(crate) fn stored(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed,
    picked: Vec<(TestCase, Vec<String>)>, files: &BTreeMap<String, String>) -> Result<Stored, String> {
    let store = world.store;
    let ids: Vec<String> = picked.iter().map(|(case, _)| case.id.clone()).collect();
    let regs = store.registrations_of(&ids)?;
    let observations = store.observations_of(&ids)?;
    let groups = groups_for(store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
    let mut pending = store.pending_of(&ids)?;
    let current = |row: &Row| match row.kind.as_str() {
        NODE => scope.code(&row.name).0,
        _ => world.rows.current(row),
    };
    let reach = scope.reach.get(&changed.files);
    let node = scope.node(id);
    let covered = |row: &Row| id == ROOT || !matches!(row.kind.as_str(), WT | STAT | LIST) || within(&node.paths, &row.name);
    let mut out = Stored {
        answered: Vec::new(), held: Vec::new(), to_run: Vec::new(), estimates: Vec::new(), rows: Vec::new(),
        candidates: BTreeSet::new(), claims: BTreeMap::new(), foreign: Vec::new(),
    };
    let mut retired = Vec::new();
    for (case, why) in picked {
        let file = files.get(&case.id).map_or("", String::as_str);
        let reaching = match reach.filter(|r| r.tests.contains_key(file)) {
            Some(_) if changed.files.len() == 1 => changed.files.clone(),
            Some(_) => scope.reaching(world, &changed.files, file)?,
            None => Vec::new(),
        };
        let mut claims: Vec<Row> = reaching.iter().map(|f| world.rows.now(WT, f)).collect();
        claims.extend(scope.zones.iter().filter(|z| why.contains(&format!("reaches {z}, which changed")))
            .map(|z| Row::new(NODE, z.as_str(), scope.code(z).0)));
        let cargo = matches!(case.kind, TestKind::Cargo { .. });
        let mut seen = Vec::new();
        let mut held = Vec::new();
        let mut foreign = BTreeSet::new();
        for (key, rows) in regs.by_test.get(&case.id).into_iter().flatten() {
            if cargo && !key.starts_with(CARGO_EVIDENCE) {
                continue;
            }
            let rows = cjin_diff::expand_groups(rows, &groups);
            let recorded = claims.iter().all(|claim| rows.contains(claim));
            if !recorded || rows.iter().filter(|r| covered(r)).any(|r| current(r) != r.hash) {
                continue;
            }
            foreign.extend(rows.iter().filter(|r| r.kind == WT && !covered(r)).map(|r| r.name.clone()));
            let found: Vec<_> = observations.get(&(case.id.clone(), key.clone())).into_iter().flatten().collect();
            if !found.is_empty() {
                held.extend(rows);
            }
            seen.extend(found);
        }
        match answer_of(&seen) {
            Some(mut answer) => {
                if answer.outcome != "pass" {
                    answer.message = store.output_for(&answer.result_id)?.unwrap_or_default();
                }
                out.foreign.extend(outside_reads(scope, level, &case.id, &foreign));
                out.rows.push((case.id.clone(), held));
                out.answered.push((case, answer));
            }
            None => {
                if let Some((reason, inputs)) = pending.remove(&case.id) {
                    if inputs.iter().all(|row| world.rows.current(row) == row.hash) {
                        out.held.push((case, vec![reason]));
                        continue;
                    }
                    retired.push(case.id.clone());
                }
                let newest = regs.latest_key.get(&case.id).and_then(|key| regs.by_test.get(&case.id)?.get(key));
                out.candidates.extend(newest.into_iter().flatten().filter_map(|r| r.candidate().map(str::to_owned)));
                out.estimates.push(regs.duration_ms.get(&case.id).copied().unwrap_or(1000));
                out.claims.insert(case.id.clone(), claims);
                out.to_run.push((case, why));
            }
        }
    }
    if !retired.is_empty() {
        store.clear_pending(&retired.iter().map(String::as_str).collect::<Vec<_>>())?;
    }
    Ok(out)
}

/// The line saying `test`, of a zone at `level`, read `paths` outside its zone (ruling 5), or None when it read none.
pub(crate) fn outside_reads(scope: &Scope, level: &str, test: &str, paths: &BTreeSet<String>) -> Option<String> {
    let first = paths.iter().next()?;
    let zone = scope.tree.path_to(first).into_iter().find(|n| n.id.starts_with("zone:")).map_or("no zone".to_string(), |n| n.id.clone());
    let more = if paths.len() > 1 { format!(" and {} more files outside its zone", paths.len() - 1) } else { String::new() };
    Some(format!("{test} is declared {level} but reads {first} in {zone}{more}; those reads never make it stale."))
}
