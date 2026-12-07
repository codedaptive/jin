//! run_one: one selected check of `ccjin run`, answered from a receipt or run under the folder's lock (spec s7, s8,
//! s11, s13 `--failed`).
use super::check_base::check_base;
use super::dispute_reply::dispute_reply;
use super::other_platform_verdict::other_platform_verdict;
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
    answer_on_platform, check_definition_hash_with, check_rules_of, current_platform, dispute_for_check, flaky_counts,
    make_key, narrowed_for_platforms, standing_for_key, CheckAnswer, DefinitionHash, Narrowing, ReceiptKey, Store,
};
use runners::CoveredCode;
use std::path::Path;

/// `check`'s report and its share of the saving, for the repository whose top is `top` and its open `store`. Its
/// definition hash is made with `files`, the check files it was read from, so a measure's numbers are in its key.
/// `local` is a run with no check file (`ccjin run -- <command>`): its report is marked local and its scope is "no
/// check file". Every report says whether a `flaky` verdict counts for the check (`flaky_counts`).
///
/// The covered code (`before`, the refusal read from `selected_checks` made before the store opened, when it made one) and the check's outside inputs are read first,
/// and its narrowing made (`run_narrowing`): when either cannot be read, the check is broken and nothing starts. Only
/// receipts that narrowing admits for the platforms the check names (`narrowed_for_platforms`) dispute or answer: this
/// build's, validly signed, and by default made on this machine's platform with the tool versions it has now, under the
/// outside state it reads now (`--anywhere`: any platform and tools); a receipt it refuses shadows an older one of its
/// key and platform, so the check runs. A named other platform's receipt is taken as recorded. Unless `--failed`,
/// `--fresh`, the check's `fresh` or a run of it on this key that never finished says to run, the receipt
/// `answer_on_platform` gives when asked on this platform may answer: under `here` only this machine's own; under
/// `--sealed` only a sealed run's receipt does (spec s8). A local check's answer is in the store, where its receipts
/// are kept (spec s4). A declared check answers only from validation/jin/ (spec s7): an answer in the store alone is
/// written back there first when it is a whole run's receipt of a check file (`write_back_narrowed_locked`, under the
/// same narrowing, writes no store-only kind), and the report names the file; where it is not written, a later receipt
/// of its key standing in the directory answers, and otherwise nothing answers (`standing_answer`).
///
/// Another platform's receipt never answers in place of a run here, but it can make the check's verdict: where the
/// whole check stands on another named platform's `failed` receipt, or `flaky` one where flaky does not count
/// (`other_platform_verdict`, over the check's standing on its key), that receipt is the one the report names, beside
/// this machine's answer, or after its run, which still names the file this machine's receipt was written to.
///
/// When two of one platform dispute on its key (spec s9), the check is disputed, naming the tests they disagree on,
/// and nothing runs, unless the run settles it: a whole run under `--fresh`, or of a check marked `fresh`, runs, and
/// its receipt names the disputed receipts it replaces, oldest first. Beside a dispute it does not settle, an
/// undisputed failure answers instead, this machine's that answers or else another named platform's that makes the
/// verdict: the check is failed, the dispute named (`dispute_reply`). That failure, written back when it was in the
/// store alone, is the one receipt written beside a dispute.
///
/// Otherwise an answer stands for the check and nothing starts, and any other case runs under the folder's lock
/// (`ran_reply`), with the same narrowing. With `--failed`, the failing tests of the check's latest whole-run receipt
/// of this definition are run, never answered from a receipt; that receipt may be any build's, since it only picks the
/// tests. With none on record, or none failing, the check is unproven and nothing runs (`run_plan_for`). When a test
/// asked for by name did not run (a runner that cannot run tests by name, or a name the receipt hid), a passing run
/// (proven, or flaky where flaky counts) is unproven, naming them; any other verdict keeps its own verdict and reason.
/// What the answer, or the run's receipt, then says is `reply_with_receipt`'s: a passing one while another platform the check names has no proof of its own
/// leaves the check unproven, naming each such platform (spec s12). The report of a check that ran or was answered
/// names the disputed receipts its receipt replaced and the numbers a measure printed, and the check gives a candidate
/// count toward the saving, which `verb_run` credits once per session; a broken one, one with nothing to run, or an
/// answer left unproven for an owed platform gives none, and a disputed one gives none unless its undisputed failure
/// answers, which counts as an answer does (`dispute_reply`).
pub(crate) fn run_one(
    check: &Check,
    files: &[CheckFile],
    top: &Path,
    store: &mut Store,
    args: &RunArgs,
    local: bool,
    before: Option<Result<CoveredCode, String>>,
) -> (CheckReport, Option<RunCount>) {
    let rules = check_rules_of(check);
    let base = CheckReport { local, ..check_base(check) };
    let ((covered, definition, key), narrowing) = match ready(check, files, top, args, before) {
        Ok(ready) => ready,
        Err(why) => {
            let broken = CheckReport { verdict: Verdict::Receipt(receipts::Verdict::Broken), reason: Some(why), ..base };
            return (broken, None);
        }
    };
    let base = CheckReport { flaky_counts: flaky_counts(&rules, &narrowing), ..base };
    let all = store.receipts(&check.id);
    let stored = narrowed_for_platforms(&all, &narrowing, &rules.platforms);
    let (settles, may_answer) = settles_and_may_answer(check, args, store, &key);
    let dispute = dispute_for_check(&stored, &key, &rules);
    let standing = standing_for_key(&stored, &key, &rules, &narrowing);
    let over = |own: Option<&receipts::Receipt>| other_platform_verdict(&standing, own, &rules, &narrowing);
    let CheckAnswer { answer, owed } = answer_on_platform(&stored, &key, &rules, &current_platform());
    let (answer, file) = answer
        .filter(|a| may_answer && (a.receipt.code.sealed || !args.sealed))
        .and_then(|a| standing_answer(store, top, a, local, &key, &rules, &narrowing, args.sealed))
        .unzip();
    let latest = latest_receipt(&all, &definition).map(|stored| &stored.receipt);
    let (report, count) = match (dispute.as_ref().filter(|_| !settles), answer) {
        (Some(unsettled), answer) => {
            let failed = answer.filter(|a| a.receipt.outcome.verdict == receipts::Verdict::Failed);
            let shown = failed.or_else(|| over(None));
            dispute_reply(base, unsettled, shown.as_ref(), &owed, store, &key)
        }
        (None, Some(answer)) => {
            let shown = over(Some(&answer.receipt)).map_or(answer.receipt, |other| other.receipt);
            reply_with_receipt(base, &shown, None, &owed, store, &key)
        }
        (None, None) => match run_plan_for(check, files, top, covered, latest, dispute, args, local, &narrowing) {
            Ok(plan) => ran_reply(base, plan, &owed, store, &key, &|own| over(Some(own))),
            Err(reason) => (CheckReport { verdict: Verdict::Unproven, reason: Some(reason), ..base }, None),
        },
    };
    (CheckReport { receipt_file: file.flatten().or(report.receipt_file), ..report }, count)
}

/// The covered code, definition hash and key `covered_and_key` gives from `before`, and the narrowing the run asks
/// under (`run_narrowing`); or why the check is broken.
fn ready(
    check: &Check,
    files: &[CheckFile],
    top: &Path,
    args: &RunArgs,
    before: Option<Result<CoveredCode, String>>,
) -> Result<((CoveredCode, String, ReceiptKey), Narrowing), String> {
    Ok((covered_and_key(check, files, top, before)?, run_narrowing(check, top, args)?))
}

/// The code `check` covers in the repository at `top` (`before` when already read, its error the check's; with None
/// read here), its definition hash made with `files`, and its key; or why the check is broken.
fn covered_and_key(
    check: &Check,
    files: &[CheckFile],
    top: &Path,
    before: Option<Result<CoveredCode, String>>,
) -> Result<(CoveredCode, String, ReceiptKey), String> {
    let covered = before.unwrap_or_else(|| runners::cover::read_covered_code(check, top))?;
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
