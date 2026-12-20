use crate::stored_answer::stored_answer;
use crate::stored_result::StoredResult;
use crate::judge::Judge;
use crate::prior::Prior;
use crate::scope::{within, Changed, Scope};
use crate::unbuilt::unbuilt;
use crate::World;
use cjin_cases::{TestCase, TestKind};
use cjin_nodes::ROOT;
use cjin_report::Answer;
use cjin_rows::{Row, CLAIM, NODE, WT};
use cjin_store::{groups_for, Newest, CARGO_EVIDENCE};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct Stored {
    pub prior: BTreeMap<String, Prior>,
    pub dropped: BTreeSet<String>,
    pub unreadable: BTreeSet<String>,
    pub answered: Vec<(TestCase, Answer)>,
    pub spared: Vec<(TestCase, Answer)>,
    pub to_run: Vec<(TestCase, Vec<String>)>,
    pub estimates: Vec<Option<i64>>,
    pub rows: Vec<(String, Vec<Row>)>,
    pub candidates: BTreeSet<String>,
    pub claims: BTreeMap<String, Vec<Row>>,
    pub foreign: Vec<String>,
    pub left_out: Vec<(TestCase, String)>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn stored(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed,
    picked: Vec<(TestCase, Vec<String>)>, files: &BTreeMap<String, String>, retire: bool) -> Result<Stored, String> {
    let store = world.store;
    let ids: Vec<String> = picked.iter().map(|(case, _)| case.id.clone()).collect();
    let regs = store.registrations_of(&ids)?;
    let observations = store.observations_of(&ids)?;
    let groups = groups_for(store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
    let mut pending = store.pending_of(&ids)?;
    let reach = scope.reach.get(&changed.files);
    let node = scope.node(id);
    let inside = |path: &str| id == ROOT || within(&node.paths, path);
    let checked = |file: &str| crate::claimed::file_checked(&scope.states, world.rows, file);
    let judge = Judge {
        caller_env: &world.config.caller_env,
        states: &scope.states,
        rows: world.rows,
        zone: &|z| scope.code(z).0,
        inside: &inside,
    };
    let mut out = Stored::default();
    let mut retired = Vec::new();
    for (case, why) in picked {
        let file = files.get(&case.id).map_or("", String::as_str);
        let reaching = match reach.filter(|r| r.tests.contains_key(file)) {
            Some(_) if changed.files.len() == 1 => changed.files.clone(),
            Some(_) => scope.reaching(world, &changed.files, file)?,
            None => Vec::new(),
        };
        let newest = regs.latest_key.get(&case.id).and_then(|n| n.usable()).and_then(|key| regs.by_test.get(&case.id)?.get(key));
        let newest_rows = newest.map(|rows| cjin_diff::expand_groups(rows, &groups)).unwrap_or_default();
        let mut claimed: BTreeSet<String> = reaching.into_iter().collect();
        claimed.extend(newest_rows.iter().filter(|r| r.kind == CLAIM).map(|r| r.name.clone()));
        let mut claims: Vec<Row> = claimed.iter().map(|f| Row::new(CLAIM, f.as_str(), checked(f))).collect();
        let unchecked = claims.iter().any(|row| row.hash == cjin_rows::UNCHECKED);
        if unchecked {
            for claim in &mut claims {
                claim.hash = scope.file_now(world, &claim.name);
            }
        }
        let mut zones: BTreeSet<String> = scope.tree.children(ROOT).into_iter()
            .filter(|z| why.iter().any(|w| w.starts_with(&format!("reaches {}, which changed", z.id)))).map(|z| z.id.clone()).collect();
        if scope.wide.is_some() {
            if id == ROOT {
                zones.extend(scope.tree.children(ROOT).into_iter().map(|zone| zone.id.clone()));
            } else {
                zones.insert(id.to_string());
            }
        }
        zones.extend(newest_rows.iter().filter(|r| r.kind == NODE && scope.tree.node(&r.name).is_some()).map(|r| r.name.clone()));
        claims.extend(zones.iter().map(|z| Row::new(NODE, z.as_str(), scope.code(z).0)));
        let cargo = matches!(case.kind, TestKind::Cargo { .. });
        let mut seen = Vec::new();
        let mut held = Vec::new();
        let mut keys = Vec::new();
        let mut foreign = BTreeSet::new();
        let unusable = matches!(regs.latest_key.get(&case.id), Some(Newest::Unusable));
        for (key, rows) in regs.by_test.get(&case.id).filter(|_| !unchecked && !unusable).into_iter().flatten() {
            if cargo && !key.starts_with(CARGO_EVIDENCE) {
                continue;
            }
            if !judge.holds(rows, &groups, &claims, &|r, observed| unbuilt(world, scope, changed, &case, r, observed)) {
                continue;
            }
            foreign.extend(rows.iter().filter(|r| r.kind == WT && !inside(&r.name)).map(|r| r.name.clone()));
            let found: Vec<_> = observations.get(&(case.id.clone(), key.clone())).into_iter().flatten().collect();
            if scope.full && !found.is_empty() {
                keys.push(key.clone());
            } else if !found.is_empty() {
                held.extend(cjin_diff::expand_groups(rows, &groups));
            }
            seen.extend(found);
        }
        match stored_answer(seen, |id| store.output_for(id))? {
            StoredResult::Answer(answer) if !scope.full => {
                out.foreign.extend(outside_reads(scope, level, &case.id, &foreign));
                out.rows.push((case.id.clone(), held));
                out.answered.push((case, answer));
            }
            result => {
                if !keys.is_empty() {
                    let outcome = match &result { StoredResult::Answer(a) => Some(a.outcome.clone()), _ => None };
                    out.prior.insert(case.id.clone(), Prior { outcome, keys });
                }
                if unusable || matches!(result, StoredResult::Missing(_)) {
                    out.unreadable.insert(case.id.clone());
                }
                if pending.remove(&case.id).is_some() {
                    retired.push(case.id.clone());
                }
                if let Some(path) = crate::read_left_out::read_left_out(&newest_rows, &scope.left_out, &scope.tracked) {
                    out.left_out.push((case, path));
                    continue;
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
