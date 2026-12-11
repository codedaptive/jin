//! learned_also: what `ccjin init` writes in one check's `also` from its learning run (spec s4).
use super::glob_free_folder::glob_free_folder;
use crate::report::unseen_fix;
use receipts::Verdict as R;

/// The paths to write in check `id`'s `also`, in order, and init's notes for it, in order. A run that did not start
/// or did not end (`not available`, never started, `hung`, `broken`) leaves the check as drafted, with one note
/// saying why. A run not seen whole (a program not watched) or whose reads cannot be sorted leaves it as drafted too,
/// with a note per unwatched program and one for the read error. Otherwise each `left_out` path goes into `also`,
/// except a path holding `*` or `?`, which `also` cannot hold: it gets a note naming the glob-free folder above it
/// to add instead. A path `checks::is_never_covered` names is skipped, since `also` refuses Jin's own paths.
/// `rebuilt`, the check's second learning run compiled again, picks each unwatched program's fix (`unseen_fix`).
pub(crate) fn learned_also(id: &str, learned: &runners::LearnRun, rebuilt: bool) -> (Vec<String>, Vec<String>) {
    if let Some(why) = not_ended(learned) {
        return (vec![], vec![format!("check {id} is written as drafted: {why}")]);
    }
    if !learned.unseen.is_empty() || learned.read_error.is_some() {
        let unseen = learned.unseen.iter().map(|u| {
            format!(
                "check {id} is written as drafted: {} was not watched, so what it read was not seen: {}",
                u.program.display(),
                unseen_fix(u, rebuilt)
            )
        });
        let sort = learned.read_error.iter().map(|e| format!("check {id} is written as drafted: its reads cannot be sorted: {e}"));
        return (vec![], unseen.chain(sort).collect());
    }
    let mut also = vec![];
    let mut notes = vec![];
    for path in &learned.left_out {
        if checks::is_cover_glob(path) {
            notes.push(format!(
                "check {id} read {path}, which its cover leaves out; also cannot hold a path with * or ?: add \"{}\" to also",
                glob_free_folder(path)
            ));
        } else if !checks::is_never_covered(path) {
            also.push(path.clone());
        }
    }
    (also, notes)
}

/// Why the learning run did not start or did not end, or `None` when it ran to its end.
fn not_ended(learned: &runners::LearnRun) -> Option<String> {
    let outcome = &learned.run.outcome;
    let with_reason = |what: &str| match outcome.reason.as_str() {
        "" => what.to_string(),
        reason => format!("{what}: {reason}"),
    };
    match outcome.verdict {
        R::NotAvailable => Some(format!("{} is not installed, so its learning run did not start", outcome.reason)),
        _ if learned.run.report.is_none() => Some("its learning run did not start".to_string()),
        R::Hung => Some(with_reason("its learning run hung")),
        R::Broken => Some(with_reason("its learning run broke")),
        _ => None,
    }
}
