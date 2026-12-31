use crate::World;
use cjin_store::Receipt;
use std::cell::RefCell;
use std::collections::BTreeMap;

pub(crate) fn base_receipt(
    world: &World,
    memo: &RefCell<BTreeMap<String, bool>>,
    id: &str,
    level: &str,
) -> Result<Option<Receipt>, String> {
    for (receipt, commit) in world.store.receipt_commits_of(id, level).map_err(|e| format!("4:{e}"))? {
        let Some(commit) = commit else { continue };
        let cached = memo.borrow().get(&commit).copied();
        let ancestor = match cached {
            Some(answer) => answer,
            None => {
                let answer = world.repo.is_ancestor(world.top, &commit)
                    .map_err(|e| crate::git_read_error::git_read_error("4", e))?;
                memo.borrow_mut().insert(commit, answer);
                answer
            }
        };
        if ancestor {
            return world.store.receipt(&receipt).map_err(|e| format!("4:{e}"));
        }
    }
    Ok(None)
}
