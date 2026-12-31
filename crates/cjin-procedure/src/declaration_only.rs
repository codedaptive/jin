use cjin_rows::{never_equal, Row, CLAIM, NODE, WT};
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

type Edits = Vec<(String, String, String)>;
type Probe<'a> = &'a mut dyn FnMut(Edits) -> Result<BTreeMap<String, bool>, RunFault>;

pub(crate) fn declaration_only(
    rows: &[Row],
    (own, own_now): (&str, &str),
    own_kept: &mut dyn FnMut(&str) -> Result<bool, RunFault>,
    zone_now: &dyn Fn(&str) -> Option<String>,
    zone_files: &mut dyn FnMut(&str, &str) -> Result<Edits, RunFault>,
    edits: Probe,
) -> Result<BTreeSet<Row>, RunFault> {
    let mut hashes = BTreeMap::new();
    let mut check_own = |hash: &str| -> Result<bool, RunFault> {
        if let Some(&answer) = hashes.get(hash) {
            return Ok(answer);
        }
        let answer = own_kept(hash)?;
        hashes.insert(hash.to_owned(), answer);
        Ok(answer)
    };
    let mut zones = BTreeSet::new();
    let mut kept = BTreeSet::new();
    for row in rows.iter().filter(|r| !never_equal(&r.hash)) {
        let keep = match row.kind.as_str() {
            WT | CLAIM if !own.is_empty() && row.name == own && row.hash != own_now => check_own(&row.hash)?,
            NODE if zones.insert(row) && zone_now(&row.name).is_some_and(|now| now != row.hash) => {
                zone_kept(zone_files(&row.name, &row.hash)?, own, &mut check_own, edits)?
            }
            _ => false,
        };
        if keep {
            kept.insert(row.clone());
        }
    }
    Ok(kept)
}

fn zone_kept(
    files: Edits,
    own: &str,
    own_kept: &mut dyn FnMut(&str) -> Result<bool, RunFault>,
    edits: Probe,
) -> Result<bool, RunFault> {
    if files.is_empty() {
        return Ok(false);
    }
    let declarations = edits(files.clone())?;
    if files.iter().any(|(file, _, _)| !declarations.contains_key(file)) {
        return Ok(false);
    }
    match files.iter().find(|(file, _, _)| file == own) {
        Some((_, then, _)) if !own.is_empty() => own_kept(then),
        _ => Ok(true),
    }
}

#[cfg(test)]
#[path = "declaration_only_tests.rs"]
mod declaration_only_tests;
