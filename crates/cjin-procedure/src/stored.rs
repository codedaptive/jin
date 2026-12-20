use crate::{builds_from_once::BuildsFromOnce, judge::Judge, scope::{within, Changed, Scope},
    stored_answer::stored_answer, stored_result::StoredResult, unbuilt::unbuilt, World};
use cjin_cases::{TestCase, TestKind};
use cjin_nodes::ROOT;
use cjin_report::Answer;
use cjin_rows::{Row, CLAIM, NODE, WT};
use cjin_store::{groups_for, Newest, CARGO_EVIDENCE};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct Stored {
    pub prior: BTreeMap<String, String>,
    pub holding: BTreeMap<String, Vec<String>>,
    pub dropped: BTreeSet<String>,
    pub not_shown: Vec<(String, String)>,
    pub other_build: Vec<(String, String)>,
    pub answered: Vec<(TestCase, Answer)>,
    pub spared: Vec<(TestCase, Answer)>,
    pub to_run: Vec<(TestCase, Vec<String>)>,
    pub estimates: Vec<Option<i64>>,
    pub rows: Vec<(String, Vec<Row>)>,
    pub candidates: BTreeSet<String>,
    pub claims: BTreeMap<String, Vec<Row>>,
    pub foreign: Vec<String>,
    pub said: Vec<String>,
    pub left_out: Vec<(TestCase, String)>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn stored(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed,
    picked: Vec<(TestCase, Vec<String>)>, files: &BTreeMap<String, String>, retire: bool) -> Result<Stored, String> {
    let store = world.store;
    let ids: Vec<String> = picked.iter().map(|(case, _)| case.id.clone()).collect();
    let regs = store.registrations_of(&ids)?;
    let observations = crate::held_observations::held_observations(store, &ids)?;
    let groups = groups_for(store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
    let mut pending = store.pending_of(&ids)?;
    let reach = scope.reach.get(&changed.files);
    let node = scope.node(id);
    let inside = |path: &str| id == ROOT || within(&node.paths, path);
    let checked = |file: &str| crate::claimed::file_checked(&scope.states, world.rows, file);
    let judge = Judge {
        caller_env: &world.config.caller_env, states: &scope.states, rows: world.rows,
        zone: &|z| scope.code(z).0, inside: &inside,
    };
    let mut out = Stored::default();
    let mut retired = Vec::new();
    let once = BuildsFromOnce::new(world);
    for (case, why) in picked {
        let file = files.get(&case.id).map_or("", String::as_str);
        let reaching = match reach.filter(|r| r.tests.contains_key(file)) {
            Some(_) if changed.files.len() == 1 => changed.files.clone(),
            Some(_) => scope.reaching(world, &changed.files, file)?,
            None => Vec::new(),
        };
        let latest = regs.latest_key.get(&case.id).and_then(|n| n.usable());
        let newest = latest.and_then(|key| regs.by_test.get(&case.id)?.get(key));
        let mut latest_holds = false;
        let newest_rows = newest.map(|rows| cjin_diff::expand_groups(rows, &groups)).unwrap_or_default();
        let (wider, interface, said) = crate::wider_cover::wider_cover(world, scope, id, level, &case.id, file)?;
        for line in said {
            if !out.said.contains(&line) { out.said.push(line); }
        }
        let mut claimed: BTreeSet<String> = reaching.into_iter().chain(interface).collect();
        claimed.extend(newest_rows.iter().filter(|r| r.kind == CLAIM).map(|r| r.name.clone()));
        let mut claims: Vec<Row> = claimed.iter().map(|f| Row::new(CLAIM, f.as_str(), checked(f))).collect();
        let unchecked = claims.iter().any(|row| row.hash == cjin_rows::UNCHECKED);
        if unchecked { claims.iter_mut().for_each(|claim| claim.hash = scope.file_now(world, &claim.name)); }
        let mut zones: BTreeSet<String> = scope.tree.children(ROOT).into_iter()
            .filter(|z| why.iter().any(|w| w.starts_with(&format!("reaches {}, which changed", z.id)))).map(|z| z.id.clone()).collect();
        if scope.wide.is_some() {
            if id == ROOT { zones.extend(scope.tree.children(ROOT).into_iter().map(|zone| zone.id.clone())); }
            else { zones.insert(id.to_string()); }
        }
        zones.extend(newest_rows.iter().filter(|r| r.kind == NODE && scope.tree.node(&r.name).is_some()).map(|r| r.name.clone()));
        zones.extend(wider);
        claims.extend(zones.iter().map(|z| Row::new(NODE, z.as_str(), scope.code(z).0)));
        let cargo = matches!(case.kind, TestKind::Cargo { .. });
        let (mut seen, mut held, mut keys) = (Vec::new(), Vec::new(), Vec::new());
        let mut foreign = BTreeSet::new();
        let unusable = matches!(regs.latest_key.get(&case.id), Some(Newest::Unusable));
        for (key, rows) in regs.by_test.get(&case.id).filter(|_| !unchecked && !unusable).into_iter().flatten() {
            if (cargo && !key.starts_with(CARGO_EVIDENCE))
                || !judge.holds(rows, &groups, &claims, &|r, observed| unbuilt(world, &once, scope, changed, &case, r, observed)) {
                continue;
            }
            latest_holds |= latest == Some(key);
            foreign.extend(rows.iter().filter(|r| r.kind == WT && !inside(&r.name)).map(|r| r.name.clone()));
            let found: Vec<_> = observations.get(&(case.id.clone(), key.clone())).into_iter().flatten().collect();
            if scope.full {
                keys.push(key.clone());
            } else if !found.is_empty() {
                held.extend(cjin_diff::expand_groups(rows, &groups));
            }
            seen.extend(found);
        }
        if !keys.is_empty() { out.holding.insert(case.id.clone(), keys); }
        if let Some(outcome) = crate::not_shown::not_shown(latest_holds, || {
            let Some(key) = latest else { return Ok(StoredResult::Nothing) };
            let recent = observations.get(&(case.id.clone(), key.to_owned())).into_iter().flatten();
            stored_answer(recent, |id| store.output_for(id))
        })? {
            out.not_shown.push((case.id.clone(), outcome));
            seen.clear();
        }
        let result = stored_answer(seen.iter().copied(), |id| store.output_for(id))?;
        if scope.full {
            let prior = match &result {
                StoredResult::Answer(a) => Some(a.outcome.clone()),
                _ if unchecked || unusable => crate::unjudged_prior::unjudged_prior(&case.id, latest, unusable, &observations, |id| store.output_for(id))?,
                _ => None,
            };
            out.prior.extend(prior.map(|outcome| (case.id.clone(), outcome)));
        }
        let result = match result {
            StoredResult::Answer(answer) if answer.outcome != "pass"
                && !crate::this_build::this_build(&answer.result_id, &seen, cjin_rows::jin_build()) => {
                out.other_build.push((case.id.clone(), answer.outcome));
                StoredResult::Nothing
            }
            result => result,
        };
        match result {
            StoredResult::Answer(answer) if !scope.full => {
                out.foreign.extend(outside_reads(scope, level, &case.id, &foreign));
                out.rows.push((case.id.clone(), held));
                out.answered.push((case, answer));
            }
            result => {
                if unusable || matches!(result, StoredResult::Missing(_)) {
                    out.not_shown.push((case.id.clone(), "unreadable".to_owned()));
                }
                if pending.remove(&case.id).is_some() { retired.push(case.id.clone()); }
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
    if retire && !retired.is_empty() { store.clear_pending(&retired.iter().map(String::as_str).collect::<Vec<_>>())?; }
    Ok(out)
}

pub(crate) fn outside_reads(scope: &Scope, level: &str, test: &str, paths: &BTreeSet<String>) -> Option<String> {
    let zoned: Vec<(&String, String)> = paths.iter()
        .filter_map(|p| scope.tree.path_to(p).into_iter().find(|n| n.id.starts_with("zone:")).map(|n| (p, n.id.clone())))
        .collect();
    let (first, zone) = zoned.first()?;
    let more = if zoned.len() > 1 { format!(" and {} more files outside its zone", zoned.len() - 1) } else { String::new() };
    Some(format!("{test} is declared {level} but reads {first} in {zone}{more}; those reads never make it stale."))
}
