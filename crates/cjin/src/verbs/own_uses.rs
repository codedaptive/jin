use super::init_own::Asking;
use super::init_progress::Progress;
use crate::ting_refusal::ting_refusal;
use cjin_ting::TingError;
use cjin_ting_cli::CliTing;
use std::path::Path;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn own_uses(ting: &CliTing, top: &Path, command: &str, homes: &BTreeMap<String, String>, sources: &BTreeMap<String, Vec<String>>, asking: &Asking,
    progress: &Progress) -> Result<BTreeMap<String, usize>, String> {
    progress.limit(asking.calls(sources));
    let mut out = BTreeMap::new();
    for class in &asking.classes {
        let width = Asking::width(class, sources);
        let mut sides: BTreeMap<String, Vec<[bool; 2]>> = BTreeMap::new();
        for bit in 0..width {
            for side in 0..2 {
                let files: Vec<String> = class.iter().filter_map(|zone| sources.get(zone)).flat_map(|own| {
                    own.iter().enumerate().filter(|(n, _)| (n >> bit) & 1 == side).map(|(_, f)| f.clone())
                }).collect();
                let users = users(ting, top, command, &files, &asking.filters, progress)?;
                for user in users.into_iter().filter(|f| homes.get(f).is_some_and(|z| class.contains(z))) {
                    sides.entry(user).or_insert_with(|| vec![[false; 2]; width])[bit][side] = true;
                }
            }
        }
        out.extend(sides.into_iter().map(|(test, seen)| (test, if seen.iter().any(|s| s[0] && s[1]) { 2 } else { 1 })));
    }
    Ok(out)
}

fn users(ting: &CliTing, top: &Path, command: &str, files: &[String], filters: &[String], progress: &Progress) -> Result<Vec<String>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    progress.allow(filters.len())?;
    let (reach, calls) = ting.dependents_named(files, filters).map_err(|e| ting_refusal(top, command, e))?;
    progress.asked(calls);
    if let Some(why) = reach.not_ready(&BTreeSet::new()) {
        return Err(ting_refusal(top, command, TingError::NotReady(why)));
    }
    let (sure, _) = super::split_uses::split_uses(reach);
    Ok(sure.into_iter().collect())
}
