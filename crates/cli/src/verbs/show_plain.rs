//! show_plain: one receipt's facts as plain lines, for `ccjin show` (spec s6, s7).
use receipts::{verdict_label, CodePart, Number, Receipt};

use super::command_words::command_words;
use super::cover_takes_in::cover_takes_in;
use crate::proof::tests_not_counted;
use crate::report::number_text;

/// The receipt's facts as lines, each ending "\n", labels padded to 9 characters; `folder` is the folder in the
/// repository's `validation/jin/` that holds the receipt's file, as repo-relative text, or `None` when it is only
/// in this machine's store. After `covers`, an `also`, `starts` and `pins` line each name what the cover takes in
/// beside its paths (`cover_takes_in`, spec s8), each left out when empty. The `tests` line says `not counted` when
/// the receipt's tests were not counted (`tests_not_counted`, spec s10), and a `measure` receipt shows no tests
/// count (spec s7). Each flaky test (failed, then passed on a rerun) gets a `flaky` line after the failing tests.
/// When `numbers` (a measure's named numbers, spec s7) is not empty, a `numbers` line after the tests' lines and
/// before `log` gives each as `name=value unit` (`number_text`), comma-separated. No `next:` line: the verb adds it.
pub fn show_plain(receipt: &Receipt, folder: Option<&str>, numbers: &[Number]) -> String {
    let check = &receipt.check;
    let outcome = &receipt.outcome;
    let tests = &receipt.tests;
    let mut out = String::new();
    let place = folder.map_or_else(|| "in this machine's store only".to_owned(), |folder| format!("in {folder}/"));
    line(&mut out, "receipt", &format!("{}  {place}", receipt.id));
    let level = check.level.as_ref().map(|l| format!("  level {l}")).unwrap_or_default();
    line(&mut out, "check", &format!("{}  {}{level}", check.id, check.kind));
    let reason = if outcome.reason.is_empty() { String::new() } else { format!(": {}", outcome.reason) };
    let exit = outcome.exit_code.map(|n| format!("  exit code {n}")).unwrap_or_default();
    line(&mut out, "verdict", &format!("{}{reason}{exit}", verdict_label(outcome.verdict)));
    line(&mut out, "code", &code_text(&receipt.code));
    let code = &receipt.code;
    let covers =
        if code.paths.is_empty() { code.cover.clone() } else { format!("{}: {}", code.cover, code.paths.join(", ")) };
    line(&mut out, "covers", &covers);
    for (label, items) in cover_takes_in(receipt) {
        if !items.is_empty() {
            line(&mut out, label, &items.join(", "));
        }
    }
    if let Some(words) = command_words(&check.definition) {
        line(&mut out, "command", &words.join(" "));
    }
    line(&mut out, "platform", &format!("{}  machine {}", receipt.platform, receipt.machine));
    let tools: Vec<String> = receipt.tools.iter().map(|(name, version)| format!("{name} {version}")).collect();
    line(&mut out, "tools", &if tools.is_empty() { "none".to_owned() } else { tools.join(", ") });
    if tests_not_counted(receipt) {
        line(&mut out, "tests", "not counted");
    } else if check.kind != "measure" {
        let counts = format!("{} passed, {} failed, {} skipped", tests.passed, tests.failed, tests.skipped);
        line(&mut out, "tests", &counts);
    }
    for failing in &tests.failures {
        out.push_str(&format!("  {}  {}\n", failing.place, failing.name));
        if !failing.message.is_empty() {
            out.push_str(&format!("    {}\n", failing.message));
        }
    }
    for flaky in &receipt.flaky {
        line(&mut out, "flaky", &format!("{}  {}", flaky.place, flaky.name));
        if !flaky.message.is_empty() {
            out.push_str(&format!("    {}\n", flaky.message));
        }
    }
    if !tests.missing.is_empty() {
        line(&mut out, "gone", &tests.missing.join(", "));
    }
    if !numbers.is_empty() {
        line(&mut out, "numbers", &numbers.iter().map(number_text).collect::<Vec<_>>().join(", "));
    }
    line(&mut out, "log", &format!("{} characters", receipt.log.chars));
    out
}

fn line(out: &mut String, label: &str, text: &str) {
    out.push_str(&format!("{label:<9}{text}\n"));
}

fn code_text(code: &CodePart) -> String {
    let commit = code.commit.as_deref().unwrap_or("none");
    let clean = match code.clean {
        Some(true) => "clean",
        Some(false) => "not clean",
        None => "clean unknown",
    };
    let sealed = if code.sealed { "sealed" } else { "not sealed" };
    let moved = if code.after == code.before { "" } else { "  changed during the run" };
    format!("{}  commit {commit}  {clean}  {sealed}{moved}", code.before)
}
