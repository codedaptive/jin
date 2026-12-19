use crate::claimed::file_checked;
use crate::judge::Judge;
use crate::scope::within;
use cjin_cases::{JinConfig, TestCase, TestKind};
use cjin_repo::FileStates;
use cjin_rows::{Row, RowSource, CLAIM, NODE, UNCHECKED};
use cjin_store::{Newest, Registrations, CARGO_EVIDENCE};
use std::collections::HashMap;

pub fn holding_keys(
    config: &JinConfig,
    states: &FileStates,
    rows: &dyn RowSource,
    test: &str,
    registrations: &Registrations,
    groups: &HashMap<(String, String), Vec<Row>>,
) -> Vec<String> {
    let Some(keys) = registrations.by_test.get(test) else { return Vec::new() };
    let newest = match registrations.latest_key.get(test) {
        Some(Newest::Unusable) => return Vec::new(),
        Some(Newest::Usable(key)) => keys.get(key),
        None => None,
    };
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
    let judge = Judge {
        caller_env: &config.caller_env,
        states,
        rows,
        zone: &zone,
        inside: &|path| cover.is_none_or(|(_, paths)| within(paths, path)),
    };
    let claims: Vec<Row> = newest.into_iter().flat_map(|stored| cjin_diff::expand_groups(stored, groups))
        .filter_map(|row| match row.kind.as_str() {
            CLAIM => Some(Row::new(CLAIM, &row.name, file_checked(states, rows, &row.name))),
            NODE => Some(Row::new(NODE, &row.name, zone(&row.name))),
            _ => None,
        }).collect();
    if claims.iter().any(|row| row.kind == CLAIM && row.hash == UNCHECKED) {
        return Vec::new();
    }
    let cargo = case.is_some_and(|case| matches!(case.kind, TestKind::Cargo { .. }));
    keys.iter().filter(|(key, _)| !cargo || key.starts_with(CARGO_EVIDENCE))
        .filter(|(_, stored)| judge.holds(stored, groups, &claims, &|_, _| false))
        .map(|(key, _)| key.clone()).collect()
}
