use super::{Key, State};

impl State {
    pub(super) fn version(&mut self, runner: &str, root: &str, tools: &[Key]) -> Option<((String, String), i64)> {
        if tools.is_empty() {
            return None;
        }
        let mut sorted = tools.to_vec();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        let order = self.versions.entry((runner.into(), root.into(), sorted)).or_insert_with(|| {
            self.seq += 1;
            self.seq
        });
        Some(((runner.into(), root.into()), *order))
    }
}

#[cfg(test)]
#[path = "version_tests.rs"]
mod tests;
