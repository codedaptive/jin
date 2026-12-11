//! learn_events: the events a `ccjin learn` call gives MOOT-aware mode (spec s16, "What a call files").
use super::{check_events, MootEvent};
use crate::report::unseen_fix;
use crate::seam::LearnOutcome;

/// Per outcome, in order: its check's events (`check_events`), then one event per path its cover leaves out
/// (`cover leaves out: <what>; <fix>`, the fix being its `also` line), then one per program that could not be watched
/// (`not watched: <program> (<what to do>)`), each naming the outcome's check and level.
pub fn learn_events(outcomes: &[LearnOutcome]) -> Vec<MootEvent> {
    outcomes
        .iter()
        .flat_map(|o| {
            let event = |what| MootEvent { check: o.report.id.clone(), level: o.report.level.clone(), what };
            let left_out = o.left_out.iter().map(|p| format!("cover leaves out: {}; {}", p.what, p.fix));
            let unseen =
                o.unseen.iter().map(|u| format!("not watched: {} ({})", u.program.display(), unseen_fix(u, o.rebuilt)));
            check_events(&o.report).into_iter().chain(left_out.chain(unseen).map(event).collect::<Vec<_>>())
        })
        .collect()
}
