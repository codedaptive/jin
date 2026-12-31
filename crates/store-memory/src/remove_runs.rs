use super::{Key, Run, State};

impl State {
    pub(super) fn remove_runs(&mut self, key: &Key, mut keep: impl FnMut(&mut Run) -> bool) {
        let Some(runs) = self.runs.get_mut(key) else { return };
        let run_keys = &mut self.run_keys;
        runs.retain_mut(|run| {
            let retained = keep(run);
            if !retained && run_keys.get(&run.0.id) == Some(key) {
                run_keys.remove(&run.0.id);
            }
            retained
        });
    }
}
