//! run_one: one selected check of `ccjin run`, answered from a receipt or run under the folder's lock (spec s7, s8,
//! s11, s13 `--failed`).
use super::check_base::check_base;
use super::dispute_reply::dispute_reply;
use super::ran_reply::ran_reply;
use super::reply_with_receipt::reply_with_receipt;
use super::run_narrowing::run_narrowing;
use super::run_plan_for::run_plan_for;
use super::standing_answer::standing_answer;
use crate::args::RunArgs;
use crate::proof::latest_receipt;
use crate::report::{CheckReport, Verdict};
use crate::savings::RunCount;
use checks::{Check, CheckFile};
use receipts::{
    answer_on_platform, check_definition_hash_with, check_rules_of, current_platform, dispute_for_check, make_key,
    narrowed_candidates, CheckAnswer, DefinitionHash, ReceiptKey, Store,
};
use runners::CoveredCode;
use std::path::Path;

/// `check`'s report and its share of the saving, for the repository whose top is `top` and its open `store`. Its
/// definition hash is made with `files`, the check files it was read from, so a measure's numbers are in its key.
/// `local` is a run with no check file (`ccjin run -- <command>`): its report is marked local and its scope is "no
/// check file".
///
/// The covered code is read first; when it cannot be, the check is broken and nothing starts. Only receipts this build
/// made and validly signed (`run_narrowing`) dispute or answer: another build's or an unsigned receipt does not
/// answer, and shadows an older receipt of its key and platform, so the check runs. Of those, only receipts that count for the check (from the platforms it names, any
/// platform when it names none) dispute or answer. Unless `--failed`, `--fresh`, the check's `fresh` or a run of it on
/// this key that never finished says to run, the receipt `answer_on_platform` gives when asked on this platform may
/// answer; under `--sealed` only a sealed run's receipt does (spec s8). A local check's answer is in the store, where
/// its receipts are kept (spec s4). A declared check answers only from validation/jin/ (spec s7): an answer in the
/// store alone is written back there first when it is a whole run's receipt of a check file
/// (`write_back_narrowed_locked`, under the same narrowing, writes no store-only kind), and the report names the file;
/// where it is not written, a later receipt of its key standing in the directory answers, and otherwise nothing
/// answers (`standing_answer`).
///
/// When two of one platform dispute on its key (spec s9), the check is disputed, naming the tests they disagree on,
/// and nothing runs, unless the run settles it: a whole run under `--fresh`, or of a check marked `fresh`, runs, and
/// its receipt names the disputed receipts it replaces, oldest first. Beside a dispute it does not settle, an
/// undisputed failure that answers (above) answers instead: the check is failed, the dispute named (`dispute_reply`).
/// That failure, written back when it was in the store alone, is the one receipt written beside a dispute.
///
/// Otherwise an answer stands for the check and nothing starts, and any other case runs under the folder's lock
/// (`ran_reply`). With `--failed`, the failing tests of the check's latest whole-run receipt of this definition are
/// run, never answered from a receipt; that receipt may be any build's, since it only picks the tests. With none on
/// record, or none failing, the check is unproven and nothing runs
/// (`run_plan_for`). When a test asked for by name did not run (a runner that cannot run tests by name, or a name the
/// receipt hid), a proven run is unproven, naming them; any other verdict keeps its own verdict and reason. What the
/// answer, or the run's receipt, then says is `reply_with_receipt`'s: a proven one while another platform the check
/// names has no proof of its own leaves the check unproven, naming each such platform (spec s12). The report of a
/// check that ran or was answered names the disputed receipts its receipt replaced and the numbers a measure
/// printed, and the check gives a candidate count toward the saving, which `verb_run` credits once per session; a
/// broken one, one with nothing to run, or an answer left unproven for an owed platform gives none, and a disputed
/// one gives none unless its undisputed failure answers, which counts as an answer does (`dispute_reply`).
pub(crate) fn run_one(
    check: &Check,
    files: &[CheckFile],
    top: &Path,
    store: &mut Store,
    args: &RunArgs,
    local: bool,
) -> (CheckReport, Option<RunCount>) {
    let base = CheckReport { local, ..check_base(check) };
    let (covered, definition, key) = match covered_and_key(check, files, top) {
        Ok(keyed) => keyed,
        Err(why) => {
            let broken = CheckReport { verdict: Verdict::Receipt(receipts::Verdict::Broken), reason: Some(why), ..base };
            return (broken, None);
        }
    };
    let all = store.receipts(&check.id);
    let narrowing = run_narrowing();
    let stored = narrowed_candidates(&all, &narrowing);
    let (settles, may_answer) = settles_and_may_answer(check, args, store, &key);
    let rules = check_rules_of(check);
    let dispute = dispute_for_check(&stored, &key, &rules);
    let CheckAnswer { answer, owed } = answer_on_platform(&stored, &key, &rules, &current_platform());
    let (answer, file) = answer
        .filter(|a| may_answer && (a.receipt.code.sealed || !args.sealed))
        .and_then(|a| standing_answer(store, top, a, local, &key, &rules, &narrowing, args.sealed))
        .unzip();
    let latest = latest_receipt(&all, &definition).map(|stored| &stored.receipt);
    let (report, count) = match (dispute.as_ref().filter(|_| !settles), answer) {
        (Some(unsettled), answer) => dispute_reply(base, unsettled, answer.as_ref(), &owed, store, &key),
        (None, Some(answer)) => reply_with_receipt(base, &answer.receipt, None, &owed, store, &key),
        (None, None) => match run_plan_for(check, files, top, covered, latest, dispute, args, local) {
            Ok(plan) => ran_reply(base, plan, &owed, store, &key),
            Err(reason) => (CheckReport { verdict: Verdict::Unproven, reason: Some(reason), ..base }, None),
        },
    };
    (CheckReport { receipt_file: file.flatten().or(report.receipt_file), ..report }, count)
}

/// The code `check` covers in the repository at `top`, its definition hash made with `files`, and its key; or why
/// the check is broken.
fn covered_and_key(
    check: &Check,
    files: &[CheckFile],
    top: &Path,
) -> Result<(CoveredCode, String, ReceiptKey), String> {
    let covered = runners::cover::read_covered_code(check, top)?;
    let definition = check_definition_hash_with(check, files);
    let key = make_key(&covered.hash, DefinitionHash::Hex(&definition))
        .map_err(|error| format!("ccjin cannot make this check's key: {error}"))?;
    Ok((covered, definition, key))
}

/// Whether this run settles a dispute on `key`, and whether a receipt may answer the check in place of a run. A whole
/// run under `--fresh`, or of a check marked `fresh`, settles; a `--failed` run never does, since its receipt stays in
/// the store and replaces nothing in the directory. No receipt answers `--failed`, `--fresh`, a `fresh` check, or a
/// check with a run on `key` that never finished.
fn settles_and_may_answer(check: &Check, args: &RunArgs, store: &Store, key: &ReceiptKey) -> (bool, bool) {
    let fresh = args.fresh || check.fresh == Some(true);
    (!args.failed && fresh, !(args.failed || fresh || store.unfinished(&check.id, key)))
}
