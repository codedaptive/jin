//! reproduce_exit: the exit code and next step of a `tn reproduce` answer, the first that applies (spec s9, s14).
use super::ExitStatus;
use crate::report::{ReproduceReport, Verdict};
use receipts::Verdict as R;

/// In order: a receipt that cannot be reproduced from its commit (5); a second run that hung or broke (5); a missing
/// tool (3); no tests (4); agreed (0); else it did not reproduce (1). The second run's own verdict decides only the
/// hung or broke, missing tool and no tests answers: a measure may fail (a number past its limit) and still agree.
/// An agreed run whose receipt was not kept (`unkept`) has no receipt file to save, so its next step says so
/// instead.
pub fn reproduce_exit(r: &ReproduceReport) -> (ExitStatus, String) {
    let c = &r.check;
    if let Some(reason) = &r.cannot {
        return (ExitStatus::Broke, format!("it cannot be reproduced from its commit: {reason}"));
    }
    match c.verdict {
        Verdict::Receipt(R::Hung | R::Broken) => match &c.reason {
            Some(reason) => (ExitStatus::Broke, format!("the run broke: {reason}; run again")),
            None => (ExitStatus::Broke, "the run broke; run again".to_string()),
        },
        Verdict::Receipt(R::NotAvailable) => match &c.missing_tool {
            Some(tool) => (ExitStatus::NotAvailable, format!("install {tool}")),
            // The same step `tn run` gives when no tool is named.
            None => (ExitStatus::NotAvailable, "install what the check needs: see tn checks".to_string()),
        },
        Verdict::Receipt(R::NoTests) => (ExitStatus::NoTests, "this check ran no test: see its command".to_string()),
        _ if r.agreed && r.unkept.is_some() => (
            ExitStatus::Proven,
            "it reproduced; no receipt was kept: the code it ran is not this folder's code now".to_string(),
        ),
        _ if r.agreed => (
            ExitStatus::Proven,
            "it reproduced: save the receipt file under validation/tensile/ with your work".to_string(),
        ),
        _ => (ExitStatus::Failed, "it did not reproduce: see the numbers above".to_string()),
    }
}
