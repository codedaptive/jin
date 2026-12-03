//! learn_proposal: the learning runs `ccjin init` makes of the checks it proposes, before it writes them (spec s4, s8).
//! No sibling unit test: it starts programs. The ZIT integration::init_verb_tests covers it.
use super::learned_also::learned_also;
use super::run_scratch::RunScratch;
use super::SeamError;
use checks::CheckFile;
use std::collections::BTreeMap;
use std::path::Path;

/// The paths to write in each check's `also`, keyed by its id, and init's notes, in check order.
type Learned = (BTreeMap<String, Vec<String>>, Vec<String>);

/// Each check of `text`, the proposed top jin.toml (read as `checks::read_checks` reads it, with `in_repo`), run once,
/// whole, under the tracer, in order (`runners::learn_check`, from `top`), and what `learned_also` makes of each run:
/// the paths to write in each check's `also`, keyed by its id (a check with none has no entry), and init's notes for
/// every check, in check order. Each run's log and scratch are in a folder outside the repository that is removed after
/// the run; one that cannot be made is a broken run.
pub(super) fn learn_proposal(
    top: &Path,
    text: &str,
    in_repo: &dyn Fn(&str) -> bool,
) -> Result<Learned, SeamError> {
    let draft = [CheckFile { path: "jin.toml".into(), text: text.into() }];
    let mut also = BTreeMap::new();
    let mut notes = Vec::new();
    for check in &checks::read_checks(&draft, in_repo).checks {
        let scratch = RunScratch::new()
            .map_err(|e| SeamError::Broke(format!("ccjin cannot make the run's scratch folder: {e}")))?;
        let learned = runners::learn_check(check, top, &scratch.log, &scratch.scratch, &runners::Watch::default());
        let (paths, check_notes) = learned_also(&check.id, &learned);
        if !paths.is_empty() {
            also.insert(check.id.clone(), paths);
        }
        notes.extend(check_notes);
    }
    Ok((also, notes))
}
