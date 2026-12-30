use super::{forget_keys::forget_keys, Key, Memory, State};
use cjin_store::{FileTime, Forgetting, Held, PendingBatch, SavedRun};

impl Memory {
    pub(super) fn save_replacing_into(
        &self, state: &mut State, (runs, files): (&[SavedRun], &[FileTime<'_>]), tools: (&str, &str, &[Key]),
        (replaced, kept): (&[(String, Vec<String>)], &[String]), own: Option<i64>, staged: Option<&PendingBatch>,
    ) -> (Held, bool) {
        let mut forgotten = false;
        for (test, keys) in replaced {
            for key in keys {
                forgotten |= forget_keys(
                    &self.8, state, test, std::slice::from_ref(key),
                    &Forgetting::replacing(&self.8, runs, test, key, kept),
                ) > 0;
            }
        }
        let (held, changed) = self.save_into(state, (runs, files), tools, own, staged);
        (held, changed || forgotten)
    }
}
