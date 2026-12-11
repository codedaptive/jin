//! CheckReport: the facts of one check's answer, one set for plain text and JSON.
use super::{FailingTest, OtherReceipt, TestCounts, Verdict};

/// One check's answer. The JSON form writes these fields in this order, under these names, but for `not_counted`
/// (written inside `tests`), `adhoc`, `flaky_counts`, `not_receipts` and `rerun` (not written).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CheckReport {
    /// The check's id.
    pub id: String,
    /// The check's kind.
    pub kind: String,
    /// The check's level, when it has one.
    pub level: Option<String>,
    pub verdict: Verdict,
    /// The test counts, when the run reported them.
    pub tests: Option<TestCounts>,
    /// The shown receipt's tests (on a disputed check, any of the dispute's receipts' tests) were not counted: a
    /// command check whose runner read no test results (spec s10). `tests` is then None and every answer that shows
    /// its tests says `not counted`, never a count. Not written as its own JSON member: `check_json` writes it inside
    /// `tests`.
    pub not_counted: bool,
    /// The id (16 hex) of the receipt that answered or was written.
    pub receipt: Option<String>,
    /// The repo-relative path of the receipt this run wrote.
    pub receipt_file: Option<String>,
    /// Where this run moved an earlier results file at the check's `results` path, repository-relative with `/`
    /// (spec s10); None when nothing was moved.
    pub moved_results: Option<String>,
    /// Answered from a receipt: nothing ran, unless another platform's receipt decides, when `ran_seconds` and
    /// `ran_duration` are this machine's run.
    pub answered: bool,
    /// The run's wall seconds, rounded to whole seconds, when this machine ran and its wall was measured.
    pub ran_seconds: Option<u64>,
    /// What is known of the run's wall time, when it ran: `measured` beside `ran_seconds`, else the word that says
    /// why there is no number; None when a receipt answered and this machine did not run.
    pub ran_duration: Option<receipts::DurationWord>,
    /// The failing tests the run named.
    pub failures: Vec<FailingTest>,
    /// The tests that failed and then passed on the one rerun (spec s11), with the first run's place and message.
    pub flaky: Vec<FailingTest>,
    /// The tests in the list of the check's latest whole-run receipt on this platform, a `not available` one passed
    /// over, that did not run in this one, by name (spec s7, s9): a fact, never a change to the verdict or the exit
    /// code.
    pub gone: Vec<String>,
    /// Why: the broken or hung reason, the not-available text, the unproven reason, the disputed receipts, or a
    /// failed build's first errors.
    pub reason: Option<String>,
    /// The tool to install, when a missing tool stopped the check.
    pub missing_tool: Option<String>,
    /// The covered files changed since the receipt (status).
    pub changed: Vec<String>,
    /// The verdict of the receipt shown on an unproven check (status, proven).
    pub receipt_verdict: Option<Verdict>,
    /// The platform the receipt was made on, when known.
    pub platform: Option<String>,
    /// The paths the check covers, repository-relative: as the receipt records them when one answered, else as the
    /// check declares them.
    pub covers: Vec<String>,
    /// Run with no check file: the receipt is kept in the store only.
    pub local: bool,
    /// The ad hoc check's command words (`ccjin run -- <command>`, spec s4), set with `local`: a next step runs it
    /// again by these words, since no selector names it. Empty for a declared check. Not written in JSON.
    pub adhoc: Vec<String>,
    /// The receipt that would answer is in this folder's store only, not in validation/jin/ (status).
    pub in_store_only: bool,
    /// How long before the question the shown receipt started, in whole seconds, when the answer depends on its age:
    /// under `--max-age`, or when a fresh check's receipt does not count.
    pub age_seconds: Option<u64>,
    /// The answer counted only receipts made on this machine's platform with its tool versions (`ccjin proven --here`; run and status match this machine by default and do not say so).
    pub here: bool,
    /// The tests that both passed and failed on this code, by name (spec s9), on a disputed check; empty when the dispute's tests were not counted.
    pub disputed: Vec<String>,
    /// The named platforms with no proof of their own, in the order named, on an unproven answer (spec s12); empty
    /// otherwise.
    pub owed: Vec<String>,
    /// `ccjin status` under its default `here`: each other platform the check names with its newest receipt, in the
    /// order named, shown beside this machine's answer (spec s8); empty otherwise.
    pub others: Vec<OtherReceipt>,
    /// The ids of the receipts the shown receipt stands in place of under the same key (spec s7).
    pub replaces: Vec<String>,
    /// The ids of the disputed receipts the shown receipt settled (spec s9): the answer says `once disputed`.
    pub settles: Vec<String>,
    /// The named numbers the shown receipt holds (spec s15), in the receipt's order; empty for any other check.
    pub numbers: Vec<receipts::Number>,
    /// Notes on the check that change neither the verdict nor the exit code: for `checks`, a covers glob that matches
    /// only files in git's index that are not checked out (outside a sparse cone, or deleted).
    pub notes: Vec<String>,
    pub caller_env: Vec<String>,
    /// A `flaky` verdict counts as proven for this check in this call (spec s9): the check sets `flaky_ok`, or the
    /// caller asked with `--flaky-ok`. Not written in JSON: the exit code carries it.
    pub flaky_counts: bool,
    /// The repository-relative files under validation/jin/ in the check's folder that are not receipts (spec s7), in
    /// path order: the check is unproven for them. Not written in JSON: `reason` and the next step name them.
    pub not_receipts: Vec<String>,
    /// Set when this run of the check ran because its newest receipt on this key was made on another platform or with
    /// other tool versions (spec s16); not written in JSON or text.
    pub rerun: Option<receipts::Mismatch>,
}
