use crate::chain_of::chain_of;
use crate::claimed::file_checked;
use crate::current_declared::current_declared;
use crate::judge::Judge;
use crate::older::Older;
use crate::owner_of::owner_of;
use crate::passed::passed;
use crate::places::places;
use crate::runs_at::runs_at;
use crate::scope::within;
use crate::target_level::target_level;
use crate::target_owner::target_owner;
use crate::Declared;
use cjin_cases::{path_within, JinConfig, TestCase, TestKind};
use cjin_nodes::Tree;
use cjin_repo::FileStates;
use cjin_rows::{Row, RowSource, ABSENT, CLAIM, NODE, UNCHECKED};
use cjin_runner::Chain;
use cjin_store::{groups_for, Newest, CARGO_EVIDENCE};
use std::collections::BTreeMap;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub fn holding_keys(
    config: &JinConfig, top: &Path, repo: &dyn cjin_repo::Repository, states: &FileStates,
    rows: &dyn RowSource, runners: &dyn crate::Runners, store: &dyn cjin_store::Store, test: &str,
) -> Result<Vec<String>, String> {
    let registrations = store.registrations_of(&[test.to_owned()]).map_err(|e| format!("4:{e}"))?;
    let Some(keys) = registrations.by_test.get(test) else { return Ok(Vec::new()) };
    let newest = match registrations.latest_key.get(test) {
        Some(Newest::Unusable) => return Ok(Vec::new()),
        Some(Newest::Usable(key)) => keys.get(key),
        None => None,
    };
    let groups = groups_for(store, keys.values().flatten()).map_err(|e| format!("4:{e}"))?;
    let zones: Vec<(String, Vec<String>)> = config.zones.iter().map(|z| {
        let paths = z.paths.iter().map(|p| p.trim_end_matches('/').to_string()).collect();
        (format!("zone:{}", z.name), paths)
    }).collect();
    let zone = |name: &str| match zones.iter().find(|(id, _)| id == name) {
        Some((_, paths)) => states.code_hash(paths),
        None => states.code_hash(&[String::new()]),
    };
    let case = config.runners.iter().find_map(|runner| TestCase::parse(test, runner));
    let cover = case.as_ref().map(TestCase::file).and_then(|file| {
        zones.iter().find(|(_, paths)| within(paths, &file))
    });
    let inside = |path: &str| cover.is_none_or(|(_, paths)| within(paths, path));
    let judge = Judge {
        caller_env: &config.caller_env,
        states,
        rows,
        zone: &zone,
        inside: &inside,
    };
    let claims: Vec<Row> = newest.into_iter().flat_map(|stored| cjin_diff::expand_groups(stored, &groups))
        .filter_map(|row| match row.kind.as_str() {
            CLAIM => Some(Row::new(CLAIM, &row.name, file_checked(states, rows, &row.name))),
            NODE => Some(Row::new(NODE, &row.name, zone(&row.name))),
            _ => None,
        }).collect();
    if claims.iter().any(|row| row.kind == CLAIM && row.hash == UNCHECKED) {
        return Ok(Vec::new());
    }
    let Some(locations) = test_places(config, top, repo, states, runners, test)?.filter(|found| !found.is_empty()) else {
        return Ok(Vec::new());
    };
    let observations = store.observations_of(&[test.to_owned()]).map_err(|e| format!("4:{e}"))?;
    let chain = case.as_ref().map_or(Chain::NoChain, |case| chain_of(config, runners, case));
    let receipts = match chain {
        Chain::Rows(_) => locations.iter()
            .map(|(node, level)| store.latest_receipt(node, level).map_err(|e| format!("4:{e}"))).collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    let reaches = |row: &Row| receipts.is_empty()
        || receipts.iter().any(|receipt| crate::reaches::reaches(row, receipt.as_ref(), states, rows));
    let cargo = case.is_some_and(|case| matches!(case.kind, TestKind::Cargo { .. }));
    let mut holding = Vec::new();
    for (key, stored) in keys.iter().filter(|(key, _)| !cargo || key.starts_with(CARGO_EVIDENCE)) {
        let seen = observations.get(&(test.to_owned(), key.clone()));
        let older = Older { chain: &chain, passed: &|| passed(seen, &|id| store.output_for(id)), reaches: &reaches };
        if judge.holds(stored, &groups, &claims, &|_, _| false, &older)? {
            holding.push(key.clone());
        }
    }
    Ok(holding)
}

fn test_places(
    config: &JinConfig, top: &Path, repo: &dyn cjin_repo::Repository, states: &FileStates,
    runners: &dyn crate::Runners, test: &str,
) -> Result<Option<Vec<(String, String)>>, String> {
    let Some(owner) = owner_of(config, runners, test, None)? else { return Ok(None) };
    let files: Vec<String> = states.0.iter().filter(|(_, s)| s.as_str() != ABSENT).map(|(file, _)| file.clone()).collect();
    let tree = Tree::build(&config.levels, &config.zones, &files);
    Ok(Some(if owner.ends_with('/') {
        let folder = owner.trim_end_matches('/');
        let inside = files.into_iter().filter(|file| path_within(folder, file)).map(|file| {
            let state = states.file(&file).to_owned();
            (file, state)
        }).collect();
        let declared = current_declared(repo, top, &config.levels, &inside)?.into_iter()
            .filter(|(file, read)| runs_at(&tree, file, read))
            .filter_map(|(file, read)| match read {
                Declared::Listed(word) => Some((file, word)),
                _ => None,
            }).collect();
        match target_level(&tree, folder, &declared) {
            Some(level) => target_owner(&tree, folder, &level).map(|node| (node, level)).into_iter().collect(),
            None => places(&tree, &owner, &Declared::Undeclared),
        }
    } else {
        let state = BTreeMap::from([(owner.clone(), states.file(&owner).to_owned())]);
        let level = current_declared(repo, top, &config.levels, &state)?.into_values().next().unwrap_or(Declared::Undeclared);
        places(&tree, &owner, &level)
    }))
}
