use super::init_own::Asking;
use super::init_progress::Progress;
use crate::ting_refusal::ting_refusal;
use super::ting_fault::TingFault;
use cjin_runner::RunFault;
use cjin_ting_cli::CliTing;
use std::collections::BTreeMap;

pub(crate) fn own_uses(ting: &CliTing, fault: &TingFault, homes: &BTreeMap<String, String>, sources: &BTreeMap<String, Vec<String>>, asking: &Asking,
    progress: &Progress) -> Result<BTreeMap<String, usize>, RunFault> {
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
                let users = users(ting, fault, &files, &asking.filters, progress)?;
                for user in users.into_iter().filter(|f| homes.get(f).is_some_and(|z| class.contains(z))) {
                    sides.entry(user).or_insert_with(|| vec![[false; 2]; width])[bit][side] = true;
                }
            }
        }
        out.extend(sides.into_iter().map(|(test, seen)| (test, if seen.iter().any(|s| s[0] && s[1]) { 2 } else { 1 })));
    }
    Ok(out)
}

fn users(ting: &CliTing, fault: &TingFault, files: &[String], filters: &[String], progress: &Progress) -> Result<Vec<String>, RunFault> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    progress.allow(filters.len())?;
    let (reach, calls) = ting.dependents_named(files, filters).map_err(|e| ting_refusal(fault.top, fault.command, e))?;
    progress.asked(calls);
    let reach = fault.usable(reach)?;
    let (sure, _) = super::split_uses::split_uses(reach);
    Ok(sure.into_iter().collect())
}
