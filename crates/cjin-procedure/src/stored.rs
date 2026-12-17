//! Answering picked tests from their stored results, reading only their history (rulings 5, 6, 8 and 32).
use crate::answer_of;
use crate::claimed::recorded;
use crate::scope::{within, Changed, Scope};
use crate::World;
use cjin_cases::{TestCase, TestKind};
use cjin_nodes::ROOT;
use cjin_report::Answer;
use cjin_rows::{Row, CLAIM, LIST, NODE, STAT, WT};
use cjin_store::{groups_for, CARGO_EVIDENCE};
use std::collections::{BTreeMap, BTreeSet};

/// The picked tests split into those a stored result answers, those held by a refusal whose inputs are unchanged,
/// and those that must run (each with why it was picked and its stored duration in milliseconds, if any); the rows each test that runs
/// adds to its registration, so its result says the code it was recorded at; and one line per test that read files
/// outside its zone.
pub(crate) struct Stored {
    pub answered: Vec<(TestCase, Answer)>,
    /// The tests ruling 39 left alone, each with its newest stored pass: answered in the report, never in a receipt
    /// (ruling 93).
    pub spared: Vec<(TestCase, Answer)>,
    pub held: Vec<(TestCase, Vec<String>)>,
    pub to_run: Vec<(TestCase, Vec<String>)>,
    pub estimates: Vec<Option<i64>>,
    /// The rows of the registrations that answered, by test.
    pub rows: Vec<(String, Vec<Row>)>,
    /// The files whose cases ran apart last time, from the newest registrations of the tests to run.
    pub candidates: BTreeSet<String>,
    /// The rows each test that runs adds to what it reads: Ting's claims at their content now (ruling 32) and, above
    /// the zones, the code of each zone it reaches (ruling 8).
    pub claims: BTreeMap<String, Vec<Row>>,
    pub foreign: Vec<String>,
}

/// One picked test of node `id` at `level`, with its file, judged against its stored results. A stored result answers
/// only when every row of one of its registrations still holds, every such registration judged together, where: a
/// read outside the test's zone (for a test of a zone) never makes it stale and is reported (ruling 5); each file Ting
/// claims reaches the test (the changed files that reach it now, and every file its newest registration claimed) was
/// recorded at its current content, and a file it never recorded does not answer (ruling 32); a test above the zones
/// was recorded at the code now of each zone it reaches that changed and of each zone its newest registration
/// recorded (ruling 8). A file a sparse checkout leaves out is its index entry, and it exists; a lock or toolchain
/// file read keeps its stored hash, as `row_now` says. Ting's claims are kept as `CLAIM` rows,
/// apart from what the tracer saw. A cargo registration from before build inputs were traced answers for nothing. A
/// refusal whose inputs changed is retired when `retire`; otherwise nothing is written.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stored(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed,
    picked: Vec<(TestCase, Vec<String>)>, files: &BTreeMap<String, String>, retire: bool) -> Result<Stored, String> {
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
    let stale = |row: &Row| match row.kind.as_str() {
        CLAIM => scope.file_now(world, &row.name) != row.hash,
        WT | STAT => covered(row) && crate::claimed::row_now(&scope.states, world.rows, row) != row.hash,
        _ => covered(row) && current(row) != row.hash,
    };
    let mut out = Stored {
        answered: Vec::new(), spared: Vec::new(), held: Vec::new(), to_run: Vec::new(), estimates: Vec::new(), rows: Vec::new(),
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
        let newest = regs.latest_key.get(&case.id).and_then(|key| regs.by_test.get(&case.id)?.get(key));
        let newest_rows = newest.map(|rows| cjin_diff::expand_groups(rows, &groups)).unwrap_or_default();
        let mut claimed: BTreeSet<String> = reaching.into_iter().collect();
        claimed.extend(newest_rows.iter().filter(|r| r.kind == CLAIM).map(|r| r.name.clone()));
        let mut claims: Vec<Row> = claimed.iter().map(|f| Row::new(CLAIM, f.as_str(), scope.file_now(world, f))).collect();
        let mut zones: BTreeSet<String> = scope.tree.children(ROOT).into_iter()
            .filter(|z| why.iter().any(|w| w.starts_with(&format!("reaches {}, which changed", z.id)))).map(|z| z.id.clone()).collect();
        zones.extend(newest_rows.iter().filter(|r| r.kind == NODE && scope.tree.node(&r.name).is_some()).map(|r| r.name.clone()));
        claims.extend(zones.iter().map(|z| Row::new(NODE, z.as_str(), scope.code(z).0)));
        let cargo = matches!(case.kind, TestKind::Cargo { .. });
        let mut seen = Vec::new();
        let mut held = Vec::new();
        let mut foreign = BTreeSet::new();
        for (key, rows) in regs.by_test.get(&case.id).into_iter().flatten() {
            if cargo && !key.starts_with(CARGO_EVIDENCE) {
                continue;
            }
            let read: Vec<String> = rows.iter().filter(|r| r.kind == WT && !covered(r)).map(|r| r.name.clone()).collect();
            let rows = cjin_diff::expand_groups(rows, &groups);
            if !claims.iter().all(|claim| recorded(&rows, claim)) || rows.iter().any(|r| stale(r) && !unbuilt(world, scope, changed, &case, r)) {
                continue;
            }
            foreign.extend(read);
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
                out.candidates.extend(newest.into_iter().flatten().filter_map(|r| r.candidate().map(str::to_owned)));
                out.estimates.push(regs.duration_ms.get(&case.id).copied());
                out.claims.insert(case.id.clone(), claims);
                out.to_run.push((case, why));
            }
        }
    }
    if retire && !retired.is_empty() {
        store.clear_pending(&retired.iter().map(String::as_str).collect::<Vec<_>>())?;
    }
    Ok(out)
}

/// The line saying `test`, of a zone at `level`, read `paths` in other zones (ruling 5), or None when it read none. A
/// file in no zone is no other zone's (ruling 40). `paths` are files the test opened while it ran: what it was built
/// from is never among them (ruling 57).
pub(crate) fn outside_reads(scope: &Scope, level: &str, test: &str, paths: &BTreeSet<String>) -> Option<String> {
    let zoned: Vec<(&String, String)> = paths.iter()
        .filter_map(|p| scope.tree.path_to(p).into_iter().find(|n| n.id.starts_with("zone:")).map(|n| (p, n.id.clone())))
        .collect();
    let (first, zone) = zoned.first()?;
    let more = if zoned.len() > 1 { format!(" and {} more files outside its zone", zoned.len() - 1) } else { String::new() };
    Some(format!("{test} is declared {level} but reads {first} in {zone}{more}; those reads never make it stale."))
}

/// Whether `row`, a folder's list of names that differs now, changed only by files `case`'s runner says its test is
/// not built from as its build tool resolves them now (a note beside a Swift target's sources, a folder its manifest
/// excludes): every changed file below the folder, against the base or the node's receipt, is one. Such a change
/// leaves the test's stored result standing, as it picks no test (k14 review); one the runner cannot tell about does
/// not.
fn unbuilt(world: &World, scope: &Scope, changed: &Changed, case: &TestCase, row: &Row) -> bool {
    if row.kind != LIST {
        return false;
    }
    let Some(runner) = world.config.runner(&case.runner) else { return false };
    let below: BTreeSet<&String> = changed.files.iter().chain(&scope.moved)
        .filter(|file| row.name == "." || within(std::slice::from_ref(&row.name), file)).collect();
    !below.is_empty() && below.iter().all(|file| world.runners.runner(&runner.kind).builds_from(case, file) == Some(false))
}
