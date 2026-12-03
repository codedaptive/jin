//! wired_status: what `ccjin status` answers through the checks, receipts and runners crates (spec s8).
use super::check_base::check_base;
use super::declared_checks::declared_checks;
use super::disk_reader::DiskReader;
use super::index_paths::index_paths;
use super::narrowing_for::narrowing_for;
use super::problem_from_checks::problem_from_checks;
use super::with_receipt_parts::with_receipt_parts;
use super::SeamError;
use crate::args::StatusArgs;
use crate::proof::{check_status, select_checks, selection_cover, StatusReads};
use crate::report::CheckReport;
use std::path::Path;

/// The checks `args` selects in the repository holding `folder`, each answered from the receipts the store
/// `.jin/` knows of on the code it covers as it stands now; a check whose code cannot be read is unproven,
/// with why, all under `args`' `--anywhere`, `--max-age` and `--flaky-ok`, with one time asked for every check. It
/// starts no check; by default it asks each selected check's tools their versions, as that check's run would, and
/// counts a receipt only where it was made on this machine's platform with those versions, while each other platform
/// the check names is taken by its receipts as recorded (`narrowed_for_platforms`); `--anywhere` counts any platform
/// and tools and asks no version. `--here` changes nothing. It does not read the checks' outside inputs (spec s8).
/// Opening the store rebuilds a missing or stale index from validation/jin/ (item 5); a receipt in the store alone
/// never proves (spec s7). A receipt without a valid signature by the build that made it, whatever that build
/// (receipts' lookup), is dropped before the check is answered, with any older receipt of its key and platform it
/// shadows, so neither is shown, not even as the receipt the check nearly had. A check whose receipts in the directory
/// disagree on its code is disputed, naming the tests that both passed and failed as their lists and skipped names in
/// validation/jin/ and the store give them; an answer whose receipt settled a dispute names the receipts it replaced
/// (once disputed), and one of a measure shows the numbers its receipt holds. Under the default `here`, each
/// answer lists each other named platform's newest receipt beside it (`others`). Any problem in the check files is
/// the answer; no check selected is an empty answer.
pub(crate) fn wired_status(folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
    let d = declared_checks(folder)?;
    if !d.checked.problems.is_empty() {
        return Err(SeamError::Problems(d.checked.problems.iter().map(problem_from_checks).collect()));
    }
    let reader = DiskReader { top: d.top.clone(), paths: d.paths.clone() };
    let cover = |c: &checks::Check| selection_cover(c, &reader);
    let index = index_paths(&d)?;
    let selected = select_checks(&d.checked.checks, &args.selectors, args.level.as_deref(), &index, &cover);
    if selected.is_empty() {
        return Ok(Vec::new());
    }
    let store = receipts::open_store(&d.top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    // One read of the folder answers every selected check: each takes its hash from it, and only a check whose
    // receipt is on other covered code copies its entries (`covered_code`), to name what changed.
    let folder = runners::read_folder(&d.top);
    let disputed_tests = |dispute: &receipts::Dispute| store.disputed_tests_in_folder(dispute);
    let covered_code = |c: &checks::Check| folder.as_ref().map_err(Clone::clone).and_then(|f| runners::covered_code_in(f, c));
    let reads = StatusReads { disputed_tests: &disputed_tests, covered_code: &covered_code };
    let now = receipts::now_ms();
    let versions = |c: &checks::Check| runners::tool_versions(c, &d.top);
    Ok(selected
        .into_iter()
        .map(|c| {
            let hash = folder.as_ref().map_err(Clone::clone).and_then(|f| runners::covered_hash_in(f, c));
            let narrowing = narrowing_for(c, &versions, !args.anywhere, args.max_age_ms, args.flaky_ok, now);
            let hash = hash.as_deref().map_err(String::as_str);
            let platforms = receipts::check_rules_of(c).platforms;
            let candidates = receipts::narrowed_for_platforms(&store.receipts(&c.id), &narrowing, &platforms);
            let report = check_status(c, &d.files, check_base(c), hash, &candidates, &narrowing, &reads);
            with_receipt_parts(report, &store)
        })
        .collect())
}
