use crate::declaration_edits::declaration_edits;
use crate::scope::Scope;
use crate::World;
use cjin_store::Receipt;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn holder_renewed(world: &World, scope: &Scope, receipt: &Receipt, renewed: &BTreeSet<&str>, owner: Option<&str>,
    seen: &mut BTreeMap<String, bool>) -> Result<bool, cjin_runner::RunFault> {
    let Some(file) = owner.filter(|file| renewed.contains(file)) else { return Ok(false) };
    if scope.declared.contains_key(file) {
        return Ok(true);
    }
    if let Some(answer) = seen.get(file) {
        return Ok(*answer);
    }
    let then = receipt.files.get(file).cloned().unwrap_or_else(|| "-".into());
    let edit = [(file.to_string(), then, scope.states.file(file).to_string())];
    let answer = !declaration_edits(world.repo, world.top, &scope.kept_test_files, &edit)?.contains_key(file);
    seen.insert(file.to_string(), answer);
    Ok(answer)
}
