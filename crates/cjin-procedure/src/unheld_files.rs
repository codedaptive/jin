use crate::held_here::held_here;
use crate::prove::Run;
use crate::scope::Changed;
use crate::select::select;
use crate::selection::Selection;
use cjin_runner::RunFault;
use cjin_store::Receipt;
use std::collections::BTreeSet;

fn remove_held(run: &Run, id: &str, receipt: &Receipt, picked: &mut Selection) -> Result<(), RunFault> {
    let mut held_ids = BTreeSet::new();
    let mut files = BTreeSet::new();
    for held in &receipt.tests {
        picked.ids.remove(&held.test);
        held_ids.insert(held.test.as_str());
        if let Some(file) = crate::write::file_of(run.world, &held.test)? {
            files.insert(file);
        }
    }
    let mut fully_held = Vec::new();
    for file in files {
        let Some(tests) = crate::spare::listed_tests(run.world, &run.scope, id, &file, picked, run.ask.include_ignored)? else { continue };
        if !tests.is_empty() && tests.iter().all(|test| held_ids.contains(test.as_str())) {
            fully_held.push(file);
        }
    }
    for file in fully_held {
        picked.files.remove(&file);
        picked.uncertain.remove(&file);
    }
    Ok(())
}

pub(crate) fn unheld_files(run: &Run, id: &str, level: &str, changed: &Changed, receipt: &Receipt) -> Result<Selection, RunFault> {
    let scope = &run.scope;
    let mut picked = Selection::default();
    if !changed.base.is_empty() {
        let base = Changed { files: changed.base.clone(), ..Changed::default() };
        picked = select(run.world, scope, id, level, &base, None, &run.ignored, run.ask.include_ignored, &mut Vec::new())?;
        remove_held(run, id, receipt, &mut picked)?;
    }
    let receipt = &receipt.id()[..12];
    for file in scope.moved.iter().filter(|file| {
        if scope.declared.contains_key(*file) {
            return held_here(scope, id, level, file, file);
        }
        crate::pick_undeclared::pick_undeclared(scope, id, level, file)
    }) {
        picked.uncertain.remove(file);
        Selection::add(&mut picked.files, file, format!("new or changed test file under partial receipt {receipt}"));
    }
    Ok(picked)
}
