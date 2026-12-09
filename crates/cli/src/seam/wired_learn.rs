//! wired_learn: what `ccjin learn` does through the checks and runners crates (spec s6 `ccjin learn`, s8).
//! No sibling unit test: it starts programs. The ZIT integration::learn_verb_tests proves it.
use super::learn_outcome_from::learn_outcome_from;
use super::run_scratch::RunScratch;
use super::selected_checks::selected_checks;
use super::{LearnOutcome, SeamError};
use crate::args::LearnArgs;
use std::path::Path;

/// The checks `args` selects in the repository holding `folder`, each run once, whole, under the tracer, in order
/// (`runners::learn_check`), with one outcome each. Selection refuses as `ccjin run`'s does (`selected_checks`); no
/// check selected is an empty answer. No store is opened and no receipt is written. Each run's log and scratch are
/// in a folder outside the repository that is removed after the run. For a results-file (junit) check, the
/// runners crate first moves an earlier results file into the repository's `.jin/moved-results/`, where it is kept
/// until `ccjin clean` removes it by its move age, and the report names it. The run's own results file stays where the
/// check wrote it.
pub(super) fn wired_learn(folder: &Path, args: &LearnArgs) -> Result<Vec<LearnOutcome>, SeamError> {
    let (top, selected, _, _) = selected_checks(folder, &args.selectors, None)?;
    let mut outcomes = Vec::new();
    for check in &selected {
        let scratch = RunScratch::new()
            .map_err(|e| SeamError::Broke(format!("ccjin cannot make the run's scratch folder: {e}")))?;
        let learned = runners::learn_check(check, &top, &scratch.log, &scratch.scratch, &runners::Watch::default());
        outcomes.push(learn_outcome_from(check, learned, &top));
    }
    Ok(outcomes)
}
