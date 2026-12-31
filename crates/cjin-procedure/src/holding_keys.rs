use crate::answering_roles::answering_roles;
use crate::chain_of::chain_of;
use crate::kept_test_files::kept_test_files;
use crate::claimed::file_checked;
use crate::claimed_files::claimed_files;
use crate::current_declared::current_declared;
use crate::held_kept::held_kept;
use crate::judge::Judge;
use crate::kept_claims::kept_claims;
use crate::listed_as::listed_as;
use crate::older::Older;
use crate::owner_of::owner_of;
use crate::passed::passed;
use crate::place_cover::place_cover;
use crate::places::places;
use crate::product_place::product_place;
use crate::runs_at::runs_at;
use crate::target_level::target_level;
use crate::target_owner::target_owner;
use crate::{Declared, Known};
use cjin_cases::{path_within, JinConfig, TestCase, TestKind};
use cjin_nodes::Tree;
use cjin_repo::FileStates;
use cjin_rows::{Row, RowSource, ABSENT, CLAIM, NODE, UNCHECKED, WT};
use cjin_runner::Chain;
use cjin_store::{groups_for, Newest, CARGO_EVIDENCE};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub fn holding_keys(
    config: &JinConfig, top: &Path, repo: &dyn cjin_repo::Repository, states: &FileStates,
    rows: &dyn RowSource, runners: &dyn crate::Runners, store: &dyn cjin_store::Store, test: &str,
) -> Result<Vec<String>, cjin_runner::RunFault> {
    let registrations = store.registrations_of(&[test.to_owned()]).map_err(|e| format!("4:{e}"))?;
    let Some(keys) = registrations.by_test.get(test) else { return Ok(Vec::new()) };
    rows.outside_fault().map_or(Ok(()), Err)?;
    let newest = match registrations.latest_key.get(test) {
        Some(Newest::Unusable(_)) => return Ok(Vec::new()),
        Some(Newest::Usable(key)) => keys.get(key),
        None => None,
    };
    let groups = groups_for(store, keys.values().flatten()).map_err(|e| format!("4:{e}"))?;
    let zone = |name: &str| zone_hash(config, states, name);
    let Some(case) = config.runners.iter().find_map(|runner| TestCase::parse(test, runner)) else { return Ok(Vec::new()) };
    let files: Vec<String> = states.0.iter().filter(|(_, s)| s.as_str() != ABSENT).map(|(file, _)| file.clone()).collect();
    let tree = Tree::build(&config.levels, &config.zones, &files);
    let locations = test_places(config, top, repo, states, runners, &case, &tree)?;
    if locations.is_empty() {
        return Ok(Vec::new());
    }
    let chain = chain_of(config, runners, &case);
    let receipts = match chain {
        Chain::Rows(_) => locations.iter()
            .map(|(node, level)| store.latest_receipt(node, level).map_err(|e| format!("4:{e}"))).collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    let reaches = |row: &Row| receipts.is_empty()
        || receipts.iter().any(|receipt| crate::reaches::reaches(row, receipt.as_ref(), states, rows));
    let newest_rows = newest.map(|stored| cjin_diff::expand_groups(stored, &groups)).unwrap_or_default();
    let chain_changed = newest.map(|_| changed_inputs(&chain, &reaches)).unwrap_or_default();
    let mut claims: Vec<Row> = claimed_files(Vec::new(), &newest_rows, &chain_changed, &|_| true).iter()
        .map(|file| Row::new(CLAIM, file, file_checked(states, rows, file))).collect();
    if claims.iter().any(|row| row.hash == UNCHECKED) {
        return Ok(Vec::new());
    }
    claims.extend(newest_rows.iter().filter(|row| row.kind == NODE).map(|row| Row::new(NODE, &row.name, zone(&row.name))));
    let ids: BTreeSet<&str> = locations.iter().map(|(id, _)| id.as_str()).collect();
    let covers: Vec<_> = ids.into_iter().filter_map(|id| tree.node(id))
        .map(|node| place_cover(&node.id, &node.paths)).collect();
    let judges: Vec<Judge> = covers.iter()
        .map(|inside| Judge { caller_env: &config.caller_env, states, rows, zone: &zone, inside }).collect();
    let cargo = matches!(case.kind, TestKind::Cargo { .. });
    let judged: Vec<_> = keys.iter().filter(|(key, _)| !cargo || key.starts_with(CARGO_EVIDENCE)).collect();
    let kept = held_kept(
        config, top, repo, states, runners, store,
        &kept_test_files(&answering_roles(store, repo, top, states, &config.runners)?, states),
        (&tree, &locations), test,
        &judged.iter().flat_map(|(_, stored)| cjin_diff::expand_groups(stored, &groups)).collect::<Vec<_>>(),
    )?;
    let observations = store.observations_of(&[test.to_owned()]).map_err(|e| format!("4:{e}"))?;
    judged.into_iter().filter_map(|(key, stored)| {
        let seen = observations.get(&(test.to_owned(), key.clone())).map(Vec::as_slice);
        let passed = || passed(test, seen, |id| store.output_for(id));
        let older = Older { chain: &chain, passed: &passed, reaches: &reaches };
        let expanded = cjin_diff::expand_groups(stored, &groups);
        let required = kept_claims(&claims, &expanded, &kept);
        holds_everywhere(&judges, stored, &groups, &required, &|r, _| kept.contains(r), &older)
            .map_err(cjin_runner::RunFault::Failed).map(|holds| holds.then(|| key.clone())).transpose()
    }).collect()
}

fn zone_hash(config: &JinConfig, states: &FileStates, name: &str) -> String {
    let paths = config.zones.iter().find(|zone| format!("zone:{}", zone.name) == name)
        .map_or_else(|| vec![String::new()], |zone| zone.paths.iter().map(|p| p.trim_end_matches('/').to_string()).collect());
    states.code_hash(&paths)
}

fn changed_inputs(chain: &Chain, reaches: &dyn Fn(&Row) -> bool) -> Vec<String> {
    match chain {
        Chain::Rows(inputs) => inputs.iter()
            .filter(|input| input.kind == WT && reaches(input)).map(|input| input.name.clone()).collect(),
        _ => Vec::new(),
    }
}

fn holds_everywhere(
    judges: &[Judge], stored: &[Row], groups: &HashMap<(String, String), Vec<Row>>, claims: &[Row],
    exempt: &dyn Fn(&Row, &[Row]) -> bool, older: &Older,
) -> Result<bool, String> {
    for judge in judges {
        if !judge.holds(stored, groups, claims, exempt, older)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn test_places(
    config: &JinConfig, top: &Path, repo: &dyn cjin_repo::Repository, states: &FileStates,
    runners: &dyn crate::Runners, case: &TestCase, tree: &Tree,
) -> Result<Vec<(String, String)>, cjin_runner::RunFault> {
    let Some(owner) = owner_of(config, runners, &case.id, false)? else { return Ok(Vec::new()) };
    Ok(if owner.ends_with('/') {
        let folder = owner.trim_end_matches('/');
        let inside = tree.root().files.iter().filter(|file| path_within(folder, file))
            .map(|file| (file.clone(), states.file(file).to_owned())).collect();
        let declared = current_declared(repo, top, &config.levels, &inside)?.into_iter()
            .filter(|(file, read)| runs_at(tree, file, read))
            .filter_map(|(file, read)| match read {
                Declared::Listed(word) => Some((file, word)),
                _ => None,
            }).collect();
        match target_level(tree, folder, &declared) {
            Some(level) => target_owner(tree, folder, &level).map(|node| (node, level)).into_iter().collect(),
            None => places(tree, &owner, &Declared::Undeclared),
        }
    } else {
        let state = BTreeMap::from([(owner.clone(), states.file(&owner).to_owned())]);
        let level = current_declared(repo, top, &config.levels, &state)?.into_values().next().unwrap_or(Declared::Undeclared);
        if level == Declared::Undeclared
            && config.runner(&case.runner).is_some_and(|r| listed_as(case, &owner, runners.runner(&r.kind)) == Known::Product) {
            product_place(tree, &owner).into_iter().collect()
        } else {
            places(tree, &owner, &level)
        }
    })
}
