//! check_events: the events one check's answer gives MOOT-aware mode (spec s16, "What a call files").
use super::MootEvent;
use crate::report::{mismatch_text, CheckReport, FailingTest, Verdict};
use receipts::{scrub_test_name, Verdict as R};

/// The events of `report`, each naming its check and level. A check answered from a receipt is none (the trend
/// counts it), unless the answer is disputed. A flaky check names each flaky test and its place, a broken, hung or not
/// available one its reason, and a disputed one its tests that both passed and failed; test names go through
/// `scrub_test_name`. Any other verdict is no event. Then, whatever the verdict, a run forced by
/// another platform or other tool versions (`rerun`) is one more event saying what differed.
pub fn check_events(report: &CheckReport) -> Vec<MootEvent> {
    if report.answered && report.verdict != Verdict::Disputed {
        return Vec::new();
    }
    let rerun = report.rerun.as_ref().map(|m| format!("run again: {}", mismatch_text(m)));
    verdict_what(report)
        .into_iter()
        .chain(rerun)
        .map(|what| MootEvent { check: report.id.clone(), level: report.level.clone(), what })
        .collect()
}

/// What the verdict says, or None for a verdict that is no event.
fn verdict_what(report: &CheckReport) -> Option<String> {
    let because = |word: &str, why: Option<&String>| why.map_or(word.to_owned(), |why| format!("{word}: {why}"));
    match report.verdict {
        Verdict::Receipt(R::Flaky) => Some(listed("flaky", report.flaky.iter().map(flaky_test).collect(), "; ")),
        Verdict::Receipt(R::Broken) => Some(because("broken", report.reason.as_ref())),
        Verdict::Receipt(R::Hung) => Some(because("hung", report.reason.as_ref())),
        Verdict::Receipt(R::NotAvailable) => {
            Some(because("not available", report.missing_tool.as_ref().or(report.reason.as_ref())))
        }
        Verdict::Disputed => {
            Some(listed("disputed", report.disputed.iter().map(|t| scrub_test_name(t)).collect(), ", "))
        }
        _ => None,
    }
}

/// `<name> at <place>`, the name scrubbed.
fn flaky_test(test: &FailingTest) -> String {
    format!("{} at {}", scrub_test_name(&test.name), test.place)
}

/// `<word>: <items joined by sep>`, or the word alone when there are no items.
fn listed(word: &str, items: Vec<String>, sep: &str) -> String {
    if items.is_empty() {
        return word.to_owned();
    }
    format!("{word}: {}", items.join(sep))
}
