use super::Forgetting;
use crate::SavedRun;

impl<'a> Forgetting<'a> {
    pub fn replacing(runs: &[SavedRun], test: &str, kept: &'a [String]) -> Self {
        let held = runs.iter().rfind(|run| run.test == test);
        let only_passes = held.is_some_and(|run| {
            let Ok(skipped) = cjin_rows::skip(run.outcome, || Ok::<_, std::convert::Infallible>([run.output]));
            skipped
        });
        Self { kept, only_passes }
    }
}
