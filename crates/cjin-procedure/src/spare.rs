use crate::cases::id_path;
use crate::scope::{within, Scope};
use crate::selection::Selection;
use crate::judged::Judged;
use crate::owner_file::owner_file;
use crate::write::file_of;
use crate::World;
use cjin_cases::TestCase;
use cjin_report::Answer;
use std::collections::BTreeSet;

pub(crate) fn spare(world: &World, stored: &mut Judged, doubtful: &BTreeSet<String>, changed: &[String]) -> Result<(), cjin_runner::RunFault> {
    let ids: Vec<String> = stored.to_run.iter().map(|(case, _)| case.id.clone()).filter(|id| doubtful.contains(id)).collect();
    let mut spared = world.spareable(&ids, changed)?;
    let runs: Vec<_> = stored.to_run.drain(..).zip(stored.estimates.drain(..)).collect();
    for ((case, why), estimate) in runs {
        if let Some(answer) = spared.remove(&case.id) {
            stored.claims.remove(&case.id);
            stored.spared.push((case, answer));
        } else {
            stored.to_run.push((case, why));
            stored.estimates.push(estimate);
        }
    }
    Ok(())
}

pub(crate) fn spare_unlisted(world: &World, scope: &Scope, id: &str, picked: &mut Selection, unsettled: &BTreeSet<String>, ignored: bool,
    changed: &[String], findings: &mut Vec<String>) -> Result<Vec<(TestCase, Answer)>, cjin_runner::RunFault> {
    let mut left = Vec::new();
    let files: Vec<String> = picked.uncertain.keys().cloned().collect();
    let asked = picked.clone();
    for file in files {
        let known = listed_tests(world, scope, id, &file, &asked, ignored)?.unwrap_or_default();
        if known.is_empty() || known.iter().any(|test| unsettled.contains(test)) {
            continue;
        }
        let ids: Vec<String> = known.into_iter().collect();
        let spared = world.spareable(&ids, changed)?;
        if spared.len() == ids.len() {
            picked.uncertain.remove(&file);
            if ids.iter().any(|test| picked.ids.contains_key(test)) {
                continue;
            }
            left.extend(spared.into_iter().filter_map(|(test, answer)| {
                world.config.runners.iter().find_map(|runner| TestCase::parse(&test, runner)).map(|case| (case, answer))
            }));
            findings.push(format!(
                "{file}: reached only through uncertain edges; each of its {} tests an earlier listing named was seen to read \
                 files and last passed, so it is left alone before anything is listed or built.", ids.len()
            ));
        }
    }
    Ok(left)
}

pub(crate) fn listed_tests(world: &World, scope: &Scope, id: &str, file: &str, picked: &Selection, ignored: bool) -> Result<Option<BTreeSet<String>>, cjin_runner::RunFault> {
    let mut known = BTreeSet::new();
    let mut runners = 0;
    for runner in &world.config.runners {
        let roots: Vec<&String> = runner.roots.iter().map(|root| &root.path).filter(|root| within(std::slice::from_ref(*root), file)).collect();
        if roots.is_empty() {
            continue;
        }
        runners += 1;
        let mut sources = BTreeSet::new();
        for root in roots {
            let (present, left_out) = crate::cases::targets(scope, id, runner, root, picked);
            let holding: Vec<String> = present.into_iter().chain(left_out)
                .filter(|source| within(std::slice::from_ref(source), file)).collect();
            if holding.is_empty() {
                sources.insert(root.clone());
            }
            sources.extend(holding);
        }
        for source in sources {
            let now = |row: &cjin_rows::Row| world.rows.current(row);
            let Some(inventory) = cjin_discovery::matching_listing(world.store, &cjin_cases::source_key(&runner.name, &source), &now)? else {
                return Ok(None);
            };
            for test in inventory.tests.into_iter().chain(inventory.ignored.into_iter().filter(|_| ignored)) {
                let Some(case) = TestCase::parse(&test, runner) else { continue };
                let path = id_path(&case);
                if within(&[path.trim_end_matches('/').to_string()], file)
                    && (owner_file(world, &test)?.as_deref() == Some(file) || file_of(world, &test)?.as_deref() == Some(file)) {
                    known.insert(test);
                }
            }
        }
    }
    Ok((runners > 0).then_some(known))
}
