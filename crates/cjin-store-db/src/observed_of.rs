use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};
use cjin_store::{Observation, Observed};
use std::collections::HashMap;

type Sets = HashMap<i64, Result<Option<String>, String>>;

pub(super) fn observed_of(
    test: &str,
    rows: &[StorageRow],
    sets: Option<&Sets>,
) -> HashMap<(String, String), Observed> {
    let mut groups: HashMap<&str, Vec<&StorageRow>> = HashMap::new();
    let mut unknown = None;
    for row in rows {
        if matches!(row.get("forgotten"), Some(Int(n)) if *n != 0) {
            continue;
        }
        if let Some(Text(key)) = row.get("key") {
            groups.entry(key).or_default().push(row);
        } else {
            let time = match row.get("time") {
                Some(Int(time)) => *time,
                _ => i64::MAX,
            };
            if unknown.is_none_or(|(latest, _)| time > latest) {
                unknown = Some((time, row));
            }
        }
    }
    if groups.is_empty() && unknown.is_some() {
        groups.insert("", Vec::new());
    }
    groups.into_iter().map(|(key, group)| {
        let result = match history(group, sets, unknown) {
            Ok(records) => Observed::Read(records),
            Err((row, why)) => {
                let id = match row.get("id") {
                    Some(Text(id)) => id.as_str(),
                    _ => "<unreadable id>",
                };
                Observed::Missing(format!("observation {id} for test {test}, key {key}: {why}"))
            }
        };
        ((test.into(), key.into()), result)
    }).collect()
}

fn history<'a>(
    rows: Vec<&'a StorageRow>,
    sets: Option<&Sets>,
    unknown: Option<(i64, &'a StorageRow)>,
) -> Result<Vec<Observation>, (&'a StorageRow, String)> {
    let mut records = Vec::with_capacity(rows.len());
    for row in rows {
        records.push(decode(row, sets).map_err(|why| (row, why))?);
    }
    records.sort_by_key(|(time, _)| *time);
    if let Some((cutoff, row)) = unknown {
        if records.last().is_none_or(|(time, _)| *time <= cutoff) {
            return Err((row, "unreadable key".into()));
        }
    }
    Ok(records.into_iter().map(|(_, record)| record).collect())
}

fn decode(row: &StorageRow, sets: Option<&Sets>) -> Result<(i64, Observation), String> {
    if !matches!(row.get("forgotten"), Some(Int(0))) {
        return Err("unreadable forgotten flag".into());
    }
    let Some(Text(id)) = row.get("id") else { return Err("unreadable id".into()) };
    let Some(Int(time)) = row.get("time") else { return Err("unreadable time".into()) };
    let Some(Text(outcome)) = row.get("outcome") else { return Err("unreadable outcome".into()) };
    if !matches!(outcome.as_str(), "pass" | "fail" | "error" | "skipped") {
        return Err(format!("unknown outcome {outcome}"));
    }
    Ok((*time, Observation { id: id.clone(), outcome: outcome.clone(), cjin: build_of(row, sets)? }))
}

fn build_of(row: &StorageRow, sets: Option<&Sets>) -> Result<Option<String>, String> {
    match (row.get("versions"), sets) {
        (Some(Int(0)), _) | (None | Some(Int(_)), None) => Ok(None),
        (Some(Int(version)), Some(sets)) => sets.get(version).cloned()
            .unwrap_or_else(|| Err(format!("no version set {version}"))),
        _ => Err("unreadable versions".into()),
    }
}

#[cfg(test)]
#[path = "observed_of_tests.rs"]
mod tests;
