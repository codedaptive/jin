//! check_detail: the part of a check's first line after its kind and any verdict word, which depends on the verb.
use super::{age_text, disputed_tests_text, verdict_word, CheckReport, TestCounts, Verdict};
use receipts::{duration_word_text, DurationWord, Verdict as R};

pub(crate) fn check_detail(c: &CheckReport, verb: &str) -> String {
    match (verb, c.verdict) {
        ("checks", _) => c.reason.clone().unwrap_or_default(),
        ("run", Verdict::Receipt(R::Proven | R::Failed | R::Flaky)) if c.answered => answered_detail(c),
        ("run" | "learn", Verdict::Receipt(R::Proven | R::Failed | R::Flaky)) => ran_detail(c),
        (_, Verdict::Receipt(R::Proven | R::Failed | R::Flaky)) => on_this_code_detail(c),
        (_, Verdict::Disputed) => disputed_detail(c),
        (_, Verdict::Unproven) => unproven_detail(c),
        _ => {
            let reason = match (c.verdict, &c.reason) {
                (Verdict::Receipt(R::NotAvailable), None) => {
                    Some(format!("{} is not installed", c.missing_tool.as_deref().unwrap_or_default()))
                }
                _ => c.reason.clone(),
            };
            join_present(&[reason, if verb == "run" { changed_clause(c) } else { None }])
        }
    }
}

/// `{counts}  {failed reason}  {receipt part}  once disputed`, the counts (`counts_part`), reason and `once disputed`
/// only when present. The receipt part is `receipt {receipt}{, platform}; nothing it covers has changed; not run
/// again`, or, when this machine ran its part while that receipt answers (`ran_duration` set), `receipt
/// {receipt}{, platform} decides` and then `; ` and this machine's time (`ran_time` with `ran here`) when known.
fn answered_detail(c: &CheckReport) -> String {
    let platform = c.platform.as_deref().map(|p| format!(", {p}")).unwrap_or_default();
    let id = c.receipt.as_deref().unwrap_or_default();
    let receipt = match (c.ran_duration, ran_time(c, "ran here")) {
        (None, _) => format!("receipt {id}{platform}; nothing it covers has changed; not run again"),
        (Some(_), Some(here)) => format!("receipt {id}{platform} decides; {here}"),
        (Some(_), None) => format!("receipt {id}{platform} decides"),
    };
    join_present(&[counts_part(c), failed_reason(c), Some(receipt), once_disputed(c).map(String::from)])
}

fn changed_clause(c: &CheckReport) -> Option<String> {
    let prior = c.changed_since.as_ref()?;
    let since = format!("changed since receipt {} ({})", prior.receipt, verdict_word(Verdict::Receipt(prior.verdict)));
    if c.changed_not_known {
        return Some(format!("the covered code {since}; which files is not known here"));
    }
    (!c.changed.is_empty()).then(|| format!("{} {since}", c.changed.join(", ")))
}

fn ran_detail(c: &CheckReport) -> String {
    join_present(&[
        counts_part(c),
        failed_reason(c),
        ran_time(c, "ran"),
        changed_clause(c),
        once_disputed(c).map(String::from),
        (!c.caller_env.is_empty()).then(|| format!("caller_env differs: {}", c.caller_env.join(", "))),
    ])
}

/// `not counted` when the receipt's tests were not counted (spec s10), else the counts' text when there are counts.
fn counts_part(c: &CheckReport) -> Option<String> {
    if c.not_counted {
        return Some("not counted".to_string());
    }
    c.tests.map(counts_text)
}

/// `{ran} {ran_seconds} s`, `ran` being `ran` or `ran here`; with no seconds, `{ran}, wall time {word}` when the
/// duration word says why (`not observed`); else nothing.
fn ran_time(c: &CheckReport, ran: &str) -> Option<String> {
    if let Some(s) = c.ran_seconds {
        return Some(format!("{ran} {s} s"));
    }
    let word = c.ran_duration.filter(|w| *w != DurationWord::Measured)?;
    Some(format!("{ran}, wall time {}", duration_word_text(word).replace('_', " ")))
}

/// The disputed tests (`disputed_tests_text`), or `not counted` when the dispute's tests were not counted (spec s10:
/// which tests both passed and failed cannot be known), then the reason when there is one.
fn disputed_detail(c: &CheckReport) -> String {
    let tests = if c.not_counted { "not counted".to_string() } else { disputed_tests_text(&c.disputed) };
    join_present(&[Some(tests), c.reason.clone()])
}

/// `once disputed` when the shown receipt settled a dispute, its `settles` not empty (spec s9): a proven or failed
/// answer that shows it says so (`ccjin run` and `ccjin status` fill it in). A rerun that only replaced same-key
/// receipts settled nothing, so it does not say it.
fn once_disputed(c: &CheckReport) -> Option<&'static str> {
    (!c.settles.is_empty()).then_some("once disputed")
}

/// A failed check's non-empty reason, kept on one line: a newline in it shows as `; `, the separator the runners
/// put between a build's first errors.
fn failed_reason(c: &CheckReport) -> Option<String> {
    let reason = c.reason.as_deref().filter(|r| c.verdict == Verdict::Receipt(R::Failed) && !r.is_empty())?;
    Some(reason.replace('\n', "; "))
}

/// `on this code  receipt {receipt}`, then
/// `  ({level}; {platform}; covers {covers joined ", "}; not counted; made here; {age} old; once disputed)` from the
/// ones present (`not counted` when the receipt's tests were not counted, `made here` when the answer counted only
/// this machine's receipts, the age when it depends on it, `once disputed` when the receipt settled a dispute), with
/// no parentheses when none is; then a failed check's reason, two spaces before it (a dispute on another platform
/// beside the failure).
fn on_this_code_detail(c: &CheckReport) -> String {
    let receipt = format!("on this code  receipt {}", c.receipt.as_deref().unwrap_or_default());
    let covers = (!c.covers.is_empty()).then(|| format!("covers {}", c.covers.join(", ")));
    let age = c.age_seconds.map(|s| format!("{} old", age_text(s)));
    let known: Vec<&str> = [
        c.level.as_deref(),
        c.platform.as_deref(),
        covers.as_deref(),
        c.not_counted.then_some("not counted"),
        c.here.then_some("made here"),
        age.as_deref(),
        once_disputed(c),
    ]
    .into_iter()
    .flatten()
    .collect();
    let line = if known.is_empty() { receipt } else { format!("{receipt}  ({})", known.join("; ")) };
    join_present(&[Some(line), failed_reason(c)])
}

fn unproven_detail(c: &CheckReport) -> String {
    if c.changed.is_empty() && !c.changed_not_known {
        return c.reason.clone().unwrap_or_else(|| "no receipt for this code".to_string());
    }
    let receipt = c.receipt.as_deref().unwrap_or_default();
    let old = c.receipt_verdict.map(|v| format!(" ({})", verdict_word(v))).unwrap_or_default();
    if c.changed_not_known {
        return format!("the covered code changed since receipt {receipt}{old}; which files is not known here; ccjin run runs the check again");
    }
    format!("{} changed since receipt {receipt}{old}", c.changed.join(", "))
}

/// `{n} tests` (`1 test`), plus `, {failed} failed` when any failed.
fn counts_text(t: TestCounts) -> String {
    let total = t.passed + t.failed + t.skipped;
    let noun = if total == 1 { "test" } else { "tests" };
    if t.failed == 0 {
        return format!("{total} {noun}");
    }
    format!("{total} {noun}, {} failed", t.failed)
}

/// The present parts, two spaces between them.
fn join_present(parts: &[Option<String>]) -> String {
    parts.iter().flatten().cloned().collect::<Vec<_>>().join("  ")
}
