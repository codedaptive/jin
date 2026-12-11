//! run_one: one selected check of `ccjin run`, answered from a receipt or run under its run locks (spec s7, s8,
//! s11, s13 `--failed`).
use super::check_base::check_base;
use super::covered_and_key::covered_and_key;
use super::dispute_reply::dispute_reply;
use super::keyed_cover::KeyedCover;
use super::other_platform_verdict::other_platform_verdict;
use super::outside_reads::OutsideReads;
use super::ran_reply::ran_reply;
use super::rerun_mismatch::rerun_mismatch;
use super::reply_with_receipt::reply_with_receipt;
use super::run_narrowing::run_narrowing;
use super::run_plan_for::run_plan_for;
use super::standing_answer::standing_answer;
use crate::args::RunArgs;
use crate::proof::latest_here;
use crate::report::{CheckReport, Verdict};
use crate::savings::RunCount;
use checks::{Check, CheckIndex};
use receipts::{
    answer_on_platform, check_rules_of, current_platform, dispute_for_check, flaky_counts, narrowed_for_platforms,
    standing_for_key, CheckAnswer, Narrowing, ReceiptKey, Store,
};
use runners::FolderRead;
use std::path::Path;

/// `check`'s report and its share of the saving, for the repository whose top is `top` and its open `store`. Its
/// definition hash is made with `index`, over the check files it was read from, so a measure's numbers are in its key.
/// `local` is a run with no check file (`ccjin run -- <command>`): its report is marked local, carries the command's
/// words (`adhoc`), and its scope is "no check file". Every report says whether `flaky` counts (`flaky_counts`).
///
/// The folder is read first (`before`: the read `selected_checks`' refusal made before the store opened, when it made
/// one), and from it the covered code and a package cover's paths, in one answer over the manifests as they stand
/// before the run (`covered_and_key`); the run's receipt names its files over them. The outside inputs come next, from
/// the call's kept `reads` (`OutsideReads::kept`), and the narrowing (`run_narrowing`); when any cannot be read, the
/// check is broken and nothing starts. Only receipts that narrowing admits for the platforms the check names
/// (`narrowed_for_platforms`) dispute or answer: this build's, validly signed, and by default made on this machine's
/// platform with the tool versions it has now, under that outside state (`--anywhere`: any platform and tools); a
/// receipt it refuses shadows an older one of its key and platform, so the check runs. A named other platform's receipt
/// is taken as recorded. Unless `--failed`, `--fresh`, the check's `fresh` or a run of it on this key that never
/// finished says to run, the receipt `answer_on_platform` gives when asked on this platform may answer: under `here`
/// only this machine's own; under `--sealed` only a sealed run's receipt does (spec s8). A local check's answer is in
/// the store, where its receipts are kept (spec s4). A declared check answers only from validation/jin/ (spec s7): an
/// answer in the store alone is written back there first when it is a whole run's receipt of a check file
/// (`write_back_narrowed_locked_parallel`, under the same narrowing, writes no store-only kind; a check marked
/// `parallel` takes only its own lock, then the index lock, and any other the folder's lock first, spec s11), and the
/// report names the file; where it is not written, a later receipt of its key standing in the directory answers, and
/// otherwise nothing answers (`standing_answer`).
///
/// Another platform's receipt never answers in place of a run here, but it can make the check's verdict: where the
/// whole check stands on another named platform's `failed` receipt, or `flaky` one where flaky does not count
/// (`other_platform_verdict`, over the check's standing on its key), that receipt is the one the report names, beside
/// this machine's answer, or after its run, which still names the file this machine's receipt was written to.
///
/// When two of one platform dispute on its key (spec s9), the check is disputed, naming the tests they disagree on, and
/// nothing runs, unless the run settles it: a whole run under `--fresh`, or of a check marked `fresh`, runs, and its
/// receipt names the disputed receipts in `settles`, oldest first, and in `replaces` beside every other same-key
/// receipt of the check on this platform (`run_locked`). Beside a dispute it does not settle, an undisputed failure
/// answers instead, this machine's that answers or else another named platform's that makes the verdict: the check is
/// failed, the dispute named (`dispute_reply`). That failure, written back when it was in the store alone, is the one
/// receipt written beside a dispute.
///
/// Otherwise an answer stands for the check and nothing starts, and any other case runs under its run locks
/// (`ran_reply`): before it takes them every kept read is dropped and the outside inputs read anew
/// (`OutsideReads::fresh`; a failed read breaks the check), and the plan and the wait use the narrowing with only its
/// outside state replaced by that read; the receipt records the read made under the locks (`run_locked`). A run that a
/// receipt could have answered names what kept the newest receipt of its key from answering here (`rerun_mismatch`).
/// Its test list is compared with that of the latest whole-run receipt on this platform, any build, a `not available`
/// one passed over (`latest_here`, spec s7, s13); with `--failed` that receipt's failing tests run, never answered from
/// a receipt; with none, or none failing, the check is unproven and nothing runs (`run_plan_for`). When a test asked
/// for by name did not run (a runner that cannot run tests by name, or a name the receipt hid), a passing run (proven,
/// or flaky where flaky counts) is unproven, naming them; any other verdict keeps its own verdict and reason. What the
/// answer, or the run's receipt, then says is `reply_with_receipt`'s: a passing one while another platform the check
/// names has no proof of its own leaves the check unproven, naming each such platform (spec s12). The report of a
/// check that ran or was answered names the receipts its receipt replaced and settled and the numbers a measure
/// printed, and the check gives a candidate count toward the saving, which `verb_run` credits once per session or
/// folder; a broken one, one with nothing to run, or an answer left unproven for an owed platform gives none, and a
/// disputed one gives none unless its undisputed failure answers, which counts as an answer does (`dispute_reply`).
// The arguments are what wired_run holds for the whole call; a struct of them would only be unpacked here.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_one(
    check: &Check,
    index: &CheckIndex<'_>,
    top: &Path,
    store: &mut Store,
    args: &RunArgs,
    local: bool,
    before: Option<FolderRead>,
    reads: &mut OutsideReads,
) -> (CheckReport, Option<RunCount>) {
    let rules = check_rules_of(check);
    let base = CheckReport { local, adhoc: if local { check.run.clone() } else { Vec::new() }, ..check_base(check) };
    let ready = covered_and_key(check, index, top, before)
        .and_then(|cover| Ok((cover, run_narrowing(check, top, args, reads.kept(check, top)?))));
    let (KeyedCover { covered, definition, key, package }, narrowing) = match ready {
        Ok(ready) => ready,
        Err(why) => return broken(base, why),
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
        .and_then(|a| standing_answer(store, top, a, local, &key, &rules, &narrowing, args.sealed, check.parallel))
        .unzip();
    let (report, count) = match (dispute.as_ref().filter(|_| !settles), answer) {
        (Some(unsettled), answer) => {
            let failed = answer.filter(|a| a.receipt.outcome.verdict == receipts::Verdict::Failed);
            let shown = failed.or_else(|| over(None));
            dispute_reply(base, unsettled, shown.as_ref(), &owed, store, &key, check.parallel)
        }
        (None, Some(answer)) => {
            let shown = over(Some(&answer.receipt)).map_or(answer.receipt, |other| other.receipt);
            reply_with_receipt(base, &shown, None, &owed, store, &key, check.parallel)
        }
        (None, None) => match reads.fresh(check, top).map(|now| Narrowing { outside: Some(now), ..narrowing.clone() }) {
            Err(why) => broken(base, why),
            Ok(fresh) => match run_plan_for(
                check, index, top, covered, package, latest_here(&all, &definition, &current_platform()).as_ref(),
                dispute, args, local, &fresh) {
                Ok(plan) => {
                    let (report, count) = ran_reply(base, plan, &owed, store, &key, &|own| over(Some(own)), reads);
                    let rerun = may_answer.then(|| rerun_mismatch(&all, &key, &narrowing)).flatten();
                    (CheckReport { rerun, ..report }, count)
                }
                Err(reason) => (CheckReport { verdict: Verdict::Unproven, reason: Some(reason), ..base }, None),
            },
        },
    };
    (CheckReport { receipt_file: file.flatten().or(report.receipt_file), ..report }, count)
}

/// `base` broken for `why`, with no count.
fn broken(base: CheckReport, why: String) -> (CheckReport, Option<RunCount>) {
    (CheckReport { verdict: Verdict::Receipt(receipts::Verdict::Broken), reason: Some(why), ..base }, None)
}

/// Whether this run settles a dispute on `key`, and whether a receipt may answer the check in place of a run. A whole
/// run under `--fresh`, or of a check marked `fresh`, settles; a `--failed` run never does, since its receipt stays in
/// the store and replaces nothing in the directory. No receipt answers `--failed`, `--fresh`, a `fresh` check, or a
/// check with a run on `key` that never finished.
fn settles_and_may_answer(check: &Check, args: &RunArgs, store: &Store, key: &ReceiptKey) -> (bool, bool) {
    let fresh = args.fresh || check.fresh == Some(true);
    (!args.failed && fresh, !(args.failed || fresh || store.unfinished(&check.id, key)))
}
