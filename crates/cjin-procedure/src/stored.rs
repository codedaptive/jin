use crate::add_readable::add_readable;
use crate::builds_from_once::BuildsFromOnce;
use crate::scope::{Changed, Scope};
use crate::{chain_of::chain_of, judge::Judge, older::Older, passed::passed, unbuilt::unbuilt, World};
use crate::{read_observations::read_observations, stored_answer::stored_answer};
use crate::{any_live::any_live, keys_judged::keys_judged, outside_reads::outside_reads, time_ordered::time_ordered};
use crate::{judged::Judged, stored_result::StoredResult, unread_of::unread_of};
use crate::{held_kept::held_kept, kept_claims::kept_claims};
use cjin_cases::{TestCase, TestKind};
use cjin_nodes::ROOT;
use cjin_rows::{Row, CLAIM, NODE, WT};
use cjin_runner::Chain;
use cjin_store::{groups_for, Newest, CARGO_EVIDENCE};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn stored(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed,
    picked: Vec<(TestCase, Vec<String>)>, files: &BTreeMap<String, String>) -> Result<Judged, cjin_runner::RunFault> {
    if !picked.is_empty() { world.rows.outside_fault().map_or(Ok(()), Err)?; }
    let once = BuildsFromOnce::new(world.config, world.runners);
    let store = world.store;
    let ids: Vec<String> = picked.iter().map(|(case, _)| case.id.clone()).collect();
    let regs = store.registrations_of(&ids)?;
    let observations = store.observations_of(&ids)?;
    let groups = groups_for(store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
    let mut pending = store.pending_of(&ids)?;
    let reach = scope.reach.get(&changed.files);
    let node = scope.node(id);
    let inside = crate::place_cover::place_cover(id, &node.paths);
    let checked = |file: &str| crate::claimed::file_checked(&scope.states, world.rows, file);
    let judge = Judge {
        caller_env: &world.config.caller_env, states: &scope.states, rows: world.rows,
        zone: &|z| scope.code(z).0, inside: &inside,
    };
    let reaches = |row: &Row| crate::reaches::reaches(row, changed.receipt.as_ref(), &scope.states, world.rows);
    let mut out = Judged::default();
    for (case, why) in picked {
        let file = files.get(&case.id).map_or("", String::as_str);
        let reaching = match reach.filter(|r| r.tests.contains_key(file)) {
            Some(_) if changed.files.len() == 1 => changed.files.clone(),
            Some(_) => scope.reaching(world, &changed.files, file)?,
            None => Vec::new(),
        };
        let latest_key = regs.latest_key.get(&case.id);
        let latest = latest_key.and_then(Newest::usable);
        let keys = regs.by_test.get(&case.id);
        let newest = latest.and_then(|key| keys?.get(key));
        let mut latest_holds = false;
        let newest_rows = newest.map(|rows| cjin_diff::expand_groups(rows, &groups)).unwrap_or_default();
        let claimed = crate::claimed_files::claimed_files(reaching, &newest_rows, &changed.files,
            &|file| crate::manifest_claims::manifest_claims(&why, file));
        let mut claims: Vec<Row> = claimed.iter().map(|f| Row::new(CLAIM, f.as_str(), checked(f))).collect();
        let unchecked = claims.iter().any(|row| row.hash == cjin_rows::UNCHECKED);
        if unchecked {
            for claim in &mut claims {
                claim.hash = scope.file_now(world, &claim.name);
            }
        }
        let mut zones: BTreeSet<String> = scope.tree.children(ROOT).into_iter()
            .filter(|z| why.iter().any(|w| w.starts_with(&format!("reaches {}, which changed", z.id)))).map(|z| z.id.clone()).collect();
        if scope.no_ting {
            if id == ROOT {
                zones.extend(scope.tree.children(ROOT).into_iter().map(|zone| zone.id.clone()));
            } else {
                zones.insert(id.to_string());
            }
        }
        zones.extend(newest_rows.iter().filter(|r| r.kind == NODE && scope.tree.node(&r.name).is_some()).map(|r| r.name.clone()));
        claims.extend(zones.iter().map(|z| Row::new(NODE, z.as_str(), scope.code(z).0)));
        let cargo = matches!(case.kind, TestKind::Cargo { .. });
        let (mut seen, mut held) = (Vec::new(), Vec::new());
        let output = |id: &str| store.output_for(id);
        let mut blocked = false;
        let (mut answers, mut histories) = keys_judged(&case.id, &observations, output)?;
        if let Some(Newest::Unusable(key)) = latest_key {
            add_readable(&mut histories, &observations, (case.id.clone(), key.clone()), output);
        }
        let mut foreign = BTreeSet::new();
        let unusable = matches!(latest_key, Some(Newest::Unusable(_)));
        let chain = if keys.is_some() { chain_of(world.config, world.runners, &case) } else { Chain::NoChain };
        let judged: Vec<_> = keys.into_iter().flatten()
            .filter(|(key, _)| !unchecked && !unusable && (!cargo || key.starts_with(CARGO_EVIDENCE))).collect();
        let kept = held_kept(
            world.config, world.top, world.repo, &scope.states, world.runners, world.store, &scope.kept_test_files,
            (&scope.tree, &[(id.to_string(), level.to_string())]), &case.id,
            &judged.iter().flat_map(|(_, rows)| cjin_diff::expand_groups(rows, &groups)).collect::<Vec<_>>(),
        )?;
        for (key, rows) in judged {
            let seen_here = observations.get(&(case.id.clone(), key.clone())).map(Vec::as_slice);
            let older = Older { chain: &chain, passed: &|| passed(&case.id, seen_here, output), reaches: &reaches };
            let expanded = cjin_diff::expand_groups(rows, &groups);
            let required = kept_claims(&claims, &expanded, &kept);
            if !judge.holds(rows, &groups, &required, &|r, observed| {
                kept.contains(r) || unbuilt(&once, scope, changed, &case, r, observed)
            }, &older)? {
                continue;
            }
            if latest == Some(key) {
                latest_holds = true;
                blocked = matches!(answers.get(key.as_str()), Some(StoredResult::Missing));
            }
            foreign.extend(rows.iter().filter(|r| r.kind == WT && !inside(&r.name)).map(|r| r.name.clone()));
            if any_live(seen_here, output) {
                held.extend(cjin_diff::expand_groups(rows, &groups));
            }
            if !matches!(answers.get(key.as_str()), Some(StoredResult::Missing)) {
                seen.extend(read_observations(seen_here));
            }
        }
        if let Some(outcome) = crate::not_shown::not_shown(latest_holds, || Ok(match latest_key {
            Some(Newest::Usable(key)) => answers.remove(key.as_str()).unwrap_or(StoredResult::Nothing),
            Some(Newest::Unusable(_)) => StoredResult::Missing,
            None => StoredResult::Nothing,
        }))? {
            out.not_shown.push((case.id.clone(), outcome));
            seen.clear();
            blocked = false;
        }
        let result = if blocked { StoredResult::Missing } else { stored_answer(&case.id, time_ordered(seen), None, output)? };
        out.unread.extend(unread_of(&case.id, &regs, &histories, &output, |id| store.observation_of(id))?);
        match result {
            StoredResult::Answer(answer) => {
                out.foreign.extend(outside_reads(scope, level, &case.id, &foreign));
                out.rows.push((case.id.clone(), held));
                out.answered.push((case, answer));
            }
            result @ (StoredResult::Missing | StoredResult::Nothing) => {
                if result == StoredResult::Missing {
                    out.not_shown.push((case.id.clone(), "unreadable".into()));
                }
                if pending.remove(&case.id).is_some() {
                    out.retired.push(case.id.clone());
                }
                if let Some(path) = crate::read_left_out::read_left_out(&newest_rows, &scope.left_out, &scope.tracked) {
                    out.left_out.push((case, path));
                    continue;
                }
                out.candidates.extend(newest.into_iter().flatten().filter_map(|r| r.candidate().map(str::to_owned)));
                out.estimates.push(regs.duration_ms.get(&case.id).copied().flatten());
                out.claims.insert(case.id.clone(), claims);
                out.to_run.push((case, why));
            }
        }
    }
    Ok(out)
}
