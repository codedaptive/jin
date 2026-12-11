//! next_step: the last line of every answer, the next step for its exit code (spec s9, s5).
use super::{no_match_next, ExitStatus};
use crate::proof::not_receipt_fix;
use crate::report::{CheckReport, Report, Verdict};
use crate::{run_step, shell_quote};
use receipts::Verdict as R;

/// The next step for `r` exiting with `s`, without the `next: ` prefix.
pub fn next_step(r: &Report, s: ExitStatus) -> String {
    match s {
        ExitStatus::Failed => after_failure(&r.checks),
        ExitStatus::NotAvailable => after_missing_tool(&r.checks),
        ExitStatus::NoTests => "this check ran no test: see its command".to_string(),
        ExitStatus::Broke => after_break(&r.checks),
        ExitStatus::Flaky => format!(
            "a test passed only when run again: see ccjin show {}; fix it, or count it with --flaky-ok",
            shown(r.checks.iter().filter(|c| c.verdict == Verdict::Receipt(R::Flaky) && !c.flaky_counts))
        ),
        ExitStatus::Unproven if r.partial => {
            format!("those tests pass; now the whole check: {}", rerun(&r.checks.iter().collect::<Vec<_>>(), &[]))
        }
        ExitStatus::Unproven => after_unproven(&r.checks),
        ExitStatus::Usage => match r.problems.first() {
            Some(p) => p.fix.clone(),
            None if r.verb == "checks" => "add a [[check]] table to a tracked jin.toml".to_string(),
            None => no_match_next(&r.asked),
        },
        ExitStatus::Proven if r.verb == "checks" => {
            "every check file reads clean; to prove the checks: ccjin run".to_string()
        }
        ExitStatus::Proven if r.checks.iter().any(|c| c.receipt_file.is_some()) => {
            "save the receipt files under validation/jin/ with your work".to_string()
        }
        ExitStatus::Proven => "nothing to do: every selected check is proven".to_string(),
    }
}

/// Exit 1: rerun the failed checks, with `--failed` when the run named failing tests.
fn after_failure(checks: &[CheckReport]) -> String {
    let failed: Vec<&CheckReport> = checks.iter().filter(|c| c.verdict == Verdict::Receipt(R::Failed)).collect();
    let n: usize = failed.iter().map(|c| c.failures.len()).sum();
    match n {
        0 => format!("fix the failure above, then run: {}", rerun(&failed, &[])),
        1 => format!("fix the 1 failing test above, then run: {}", rerun(&failed, &["--failed"])),
        _ => format!("fix the {n} failing tests above, then run: {}", rerun(&failed, &["--failed"])),
    }
}

/// Exit 5: with any check disputed, settle the disputed checks with a new whole run (spec s9); else run again,
/// naming the first hang's or break's reason.
fn after_break(checks: &[CheckReport]) -> String {
    let disputed: Vec<&CheckReport> = checks.iter().filter(|c| c.verdict == Verdict::Disputed).collect();
    if !disputed.is_empty() {
        return format!(
            "the receipts disagree: settle it with a new whole run: {}",
            rerun(&disputed, &["--fresh"])
        );
    }
    match checks
        .iter()
        .filter(|c| matches!(c.verdict, Verdict::Receipt(R::Hung) | Verdict::Receipt(R::Broken)))
        .find_map(|c| c.reason.as_deref())
    {
        Some(reason) => format!("the run broke: {reason}; run again"),
        None => "the run broke; run again".to_string(),
    }
}

/// Exit 6, whole: with any check's folder holding files that are not receipts (spec s7), those files, in report order,
/// removed or restored from history first (`not_receipt_fix`), then `run_unproven`'s step; else that step alone.
fn after_unproven(checks: &[CheckReport]) -> String {
    let files: Vec<String> = checks.iter().flat_map(|c| c.not_receipts.iter().cloned()).collect();
    if files.is_empty() {
        return run_unproven(checks);
    }
    format!("{}; then: {}", not_receipt_fix(&files), run_unproven(checks))
}

/// With any check owed a platform's proof (spec s12), each such check in report order is to be run on each platform it
/// is owed, after a run here of the unproven checks owed nothing; with none owed, a run.
fn run_unproven(checks: &[CheckReport]) -> String {
    let clauses: Vec<String> = checks
        .iter()
        .filter(|c| !c.owed.is_empty())
        .map(|c| format!("on {}, run: {}", platforms(&c.owed), run_step(&c.id, &c.adhoc, &[])))
        .collect();
    if clauses.is_empty() {
        return "ccjin run".to_string();
    }
    let step = format!("each platform the check names needs its own receipt: {}", clauses.join("; "));
    let here: Vec<&CheckReport> =
        checks.iter().filter(|c| c.verdict == Verdict::Unproven && c.owed.is_empty()).collect();
    if here.is_empty() {
        return step;
    }
    format!("{}; {step}", rerun(&here, &[]))
}

/// `platforms` joined ", ", with " and " before the last.
fn platforms(platforms: &[String]) -> String {
    match platforms {
        [rest @ .., last] if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => platforms.join(", "),
    }
}

/// Exit 3: install each missing tool once, in the order first named.
fn after_missing_tool(checks: &[CheckReport]) -> String {
    let mut tools: Vec<&str> = Vec::new();
    for tool in checks
        .iter()
        .filter(|c| c.verdict == Verdict::Receipt(R::NotAvailable))
        .filter_map(|c| c.missing_tool.as_deref())
    {
        if !tools.contains(&tool) {
            tools.push(tool);
        }
    }
    if tools.is_empty() {
        return "install what the check needs: see ccjin checks".to_string();
    }
    format!("install {}", tools.join(", "))
}

/// The step that runs `checks` again with `options`: one check is `run_step`'s (an ad hoc run holds exactly one check,
/// named by its words); more are `ccjin run`, each id quoted as one sh word, then each option.
fn rerun(checks: &[&CheckReport], options: &[&str]) -> String {
    if let [c] = checks {
        return run_step(&c.id, &c.adhoc, options);
    }
    let ids: Vec<String> = checks.iter().map(|c| shell_quote(&c.id)).collect();
    format!("ccjin run {}{}", ids.join(" "), options.iter().map(|o| format!(" {o}")).collect::<String>())
}

/// What `ccjin show` finds each of `checks` by, joined by spaces: a declared check's id quoted as one sh word; an ad
/// hoc check's receipt id, since no selector names an ad hoc check.
fn shown<'a>(checks: impl Iterator<Item = &'a CheckReport>) -> String {
    let by = |c: &CheckReport| c.receipt.clone().filter(|_| !c.adhoc.is_empty()).unwrap_or_else(|| shell_quote(&c.id));
    checks.map(by).collect::<Vec<_>>().join(" ")
}
