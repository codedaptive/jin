use super::{Arc, CallOrder, HashMap, Holder, State};
use crate::clear_unknown_commit::clear_unknown_commit;

fn replace(
    owners: &mut HashMap<String, (CallOrder, Arc<Holder>)>, key: &str, order: CallOrder, holder: &Arc<Holder>,
) {
    if owners.get(key).is_some_and(|(last, _)| *last > order) {
        return;
    }
    owners.insert(key.to_owned(), (order, holder.clone()));
}

impl State {
    pub(super) fn settle(&mut self, order: CallOrder, holder: &Holder) {
        let mut holder = holder.clone();
        clear_unknown_commit(&mut holder.commit);
        let holder = Arc::new(holder);
        replace(&mut self.folders, &holder.folder.to_string_lossy(), order, &holder);
        if let Some(commit) = &holder.commit {
            replace(&mut self.commits, commit, order, &holder);
        }
    }
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod tests;
