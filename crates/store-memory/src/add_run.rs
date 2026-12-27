use super::{Key, Run, State};

impl State {
    pub(super) fn add_run(&mut self, key: Key, run: Run) {
        if !run.0.id.is_empty() {
            self.run_keys.insert(run.0.id.clone(), key.clone());
        }
        self.runs.entry(key).or_default().push(run);
    }
}
