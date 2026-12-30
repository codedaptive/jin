use super::Memory;
use cjin_store::RecordTime;

impl Memory {
    pub fn tie_latest_runs(&self, test: &str) -> Result<usize, String> {
        self.access("tie_latest_runs", false, |state| {
            let mut tied = 0;
            for (key, (_, time)) in &mut state.index {
                if key.0 != test { continue; }
                let Some((obs, _, _, _, saved)) = state.runs.get_mut(key).and_then(|runs| runs.last_mut()) else {
                    continue;
                };
                *time = state.seq;
                *saved = state.seq;
                obs.time = RecordTime::At(state.seq);
                tied += 1;
            }
            Ok(tied)
        })
    }
}
