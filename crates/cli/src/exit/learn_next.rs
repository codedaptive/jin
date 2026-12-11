//! learn_next: the next step of a `ccjin learn` answer, for the exit status `learn_exit` gave it.
use super::{no_match_next, ExitStatus};
use crate::report::{unseen_fix, Verdict};
use crate::seam::LearnOutcome;
use crate::shell_quote;
use receipts::Verdict as R;

/// The next step, without its `next: ` prefix. 2: the first left-out path's `also` fix, or with none, that no check
/// matched the words `asked` (`no_match_next`). 5: the first check whose reads cannot be sorted, else the first that
/// hung or broke, to run again. 3: the fix for the first program not watched, else the first missing tool to install.
/// 0: nothing to add. Any other status (learn_exit gives none) names the verb. A check id in a `ccjin learn` step is
/// quoted as one sh word.
pub fn learn_next(outcomes: &[LearnOutcome], asked: &[String], status: ExitStatus) -> String {
    match status {
        ExitStatus::Usage => outcomes
            .iter()
            .find_map(|o| o.left_out.first())
            .map_or_else(|| no_match_next(asked), |p| p.fix.clone()),
        ExitStatus::Broke => after_break(outcomes),
        ExitStatus::NotAvailable => after_unseen(outcomes),
        ExitStatus::Proven => "nothing to add: every selected check's cover holds what its run read".to_string(),
        _ => "ccjin learn".to_string(),
    }
}

/// The first check whose reads cannot be sorted; else the first that hung or broke, with its reason when it has one.
fn after_break(outcomes: &[LearnOutcome]) -> String {
    if let Some((o, error)) = outcomes.iter().find_map(|o| o.read_error.as_ref().map(|e| (o, e))) {
        return format!(
            "the runner cannot tell its own reads from the run's: {error}; fix that, then: ccjin learn {}",
            shell_quote(&o.report.id)
        );
    }
    let broke = outcomes.iter().find(|o| matches!(o.report.verdict, Verdict::Receipt(R::Hung | R::Broken)));
    match broke {
        Some(o) => match o.report.reason.as_deref().filter(|r| !r.is_empty()) {
            Some(reason) => format!("the run broke: {reason}; run again: ccjin learn {}", shell_quote(&o.report.id)),
            None => format!("the run broke; run again: ccjin learn {}", shell_quote(&o.report.id)),
        },
        None => "ccjin learn".to_string(),
    }
}

/// The fix for the first program not watched, then the check to learn again; else the first missing tool.
fn after_unseen(outcomes: &[LearnOutcome]) -> String {
    if let Some((o, u)) = outcomes.iter().find_map(|o| o.unseen.first().map(|u| (o, u))) {
        return format!("{}, then: ccjin learn {}", unseen_fix(u, o.rebuilt), shell_quote(&o.report.id));
    }
    let missing = outcomes.iter().find(|o| o.report.verdict == Verdict::Receipt(R::NotAvailable));
    match missing.and_then(|o| o.report.missing_tool.as_deref()) {
        Some(tool) => format!("install {tool}"),
        None => "install what the check needs: see ccjin checks".to_string(),
    }
}
