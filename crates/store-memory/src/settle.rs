#[path = "clear_unknown_commit.rs"]
pub(super) mod clear_unknown_commit;

use super::{Arc, CallOrder, HashMap, Holder, State};
use clear_unknown_commit::clear_unknown_commit;
use std::hash::Hash;

fn replace<K: Eq + Hash + Clone>(
    owners: &mut HashMap<K, (CallOrder, Arc<Holder>)>, key: &K, order: CallOrder, holder: &Arc<Holder>,
) {
    if owners.get(key).is_some_and(|(last, _)| *last > order) {
        return;
    }
    owners.insert(key.clone(), (order, holder.clone()));
}

impl State {
    pub(super) fn settle(&mut self, order: CallOrder, holder: &Holder) {
        let mut holder = holder.clone();
        clear_unknown_commit(&mut holder.commit);
        let holder = Arc::new(holder);
        replace(&mut self.folders, &holder.folder, order, &holder);
        if let Some(commit) = &holder.commit {
            replace(&mut self.commits, commit, order, &holder);
        }
    }
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod tests;
