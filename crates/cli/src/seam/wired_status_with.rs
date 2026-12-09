//! wired_status_with: what `ccjin status` answers through the checks, receipts and runners crates (spec s8), with the
//! runners crate's folder read and tool versions and receipts' entry digest taken through `StatusSeams`.
//! No sibling unit test: it reads git and the store; integration/one_folder_read_tests proves it.
use super::absent_listing_failed::absent_listing_failed;
use super::check_base::check_base;
use super::declared_checks::declared_checks;
use super::disk_reader::DiskReader;
use super::index_paths::index_paths;
use super::jj_missing::jj_missing;
use super::narrowing_for::narrowing_for;
use super::problem_from_checks::problem_from_checks;
use super::receipt_read_once::receipt_read_once;
use super::refused_notes::refused_notes;
use super::shared_versions::shared_versions;
use super::status_seams::StatusSeams;
use super::stood_files::stood_files;
use super::with_receipt_parts::with_receipt_parts;
use super::without_bad_store_copies::without_bad_store_copies;
use super::SeamError;
use crate::args::StatusArgs;
use crate::proof::{check_status, problem_from_refused, select_checks, selection_cover, StatusReads};
use crate::report::CheckReport;
use std::path::Path;

/// The checks `args` selects in the repository holding `folder`, each answered from the receipts the store `.jin/`
/// knows of on the code it covers as it stands now; a check whose code cannot be read is unproven, with why, all under
/// `args`' `--anywhere`, `--max-age` and `--flaky-ok`, with one time asked for every check. It starts no check; by
/// default it asks the selected checks' tools their versions, as their runs would, once for each set of checks that ask
/// them the same way (`shared_versions`), and counts a receipt only where it was made on this machine's platform with
/// those versions, while each other platform the check names is taken by its receipts as recorded
/// (`narrowed_for_platforms`); `--anywhere` counts any platform and tools and asks no version. With no receipt left to
/// count by default, the check's receipts from any platform and tools (`reads.anywhere`) name the platform or the tool
/// that differs. `--here` changes nothing. It does not read the checks' outside inputs (spec s8). The folder is read
/// once (`seams.read_folder`; a read that failed at listing the absent paths (`absent_listing_failed`) in a jj folder
/// whose jj is missing is `SeamError::NotAvailable` jj, spec s9; any other failed read leaves each check unproven with
/// why): each check takes its hash from that read, with the package paths the hash was taken over
/// (`covered_hash_and_package_in`), so what changed is named over the same package without resolving it again; the
/// check files are indexed once (`checks::CheckIndex`) for every check's definition hash, and a check whose receipt is
/// on other covered code names what changed by digesting its covered subset (`seams.entry_digest`) from the read's own
/// entries, copying none, against the covered files that receipt's own file records (`stood_files`). A receipt file is
/// read whole (`receipt_read_once`, one answer kept per check, the last file read): that read gives the covered files,
/// and the shown receipt's parts (`with_receipt_parts`) when it is still the last read. The store is opened once the
/// check files have no problem, before any check is selected, so a status that selects none still opens it; any file
/// under validation/jin/ that its index holds as not a receipt (`refused_files`) is a problem naming it (exit 2) before
/// any answer. A store copy that is not a receipt, from any platform, whether refused when the index was built
/// (`refused_notes`) or found so when status reads it (`without_bad_store_copies`, before narrowing), is passed over,
/// so the answer is as after a deleted store and no reason names it, with one note per copy after the check's other
/// notes; a copy that cannot be read (`Io`) gets no note, and a receipt file that cannot be read leaves the check
/// standing on it unproven with why. Opening the store rebuilds a missing or stale index from validation/jin/ (item 5);
/// a receipt in the store alone never proves (spec s7). A receipt without a valid signature by the build that made it,
/// whatever that build (receipts' lookup), is dropped before the check is answered, with any older receipt of its key
/// and platform it shadows, so neither is shown, not even as the receipt the check nearly had. A check whose receipts
/// in the directory disagree on its code is disputed, naming the tests that both passed and failed (`not counted`
/// where a receipt's tests were not counted) as their lists and skipped names in validation/jin/ and the store give
/// them; an answer carries the receipts its receipt replaced and settled, one that settled a dispute saying once
/// disputed, and one of a measure shows the numbers its receipt holds.
/// Under the default `here`, each answer lists each other named platform's newest receipt beside it (`others`). Any
/// problem in the check files is the answer; no check selected is an empty answer.
pub(crate) fn wired_status_with(
    folder: &Path,
    args: &StatusArgs,
    seams: &StatusSeams<'_>,
) -> Result<Vec<CheckReport>, SeamError> {
    let d = declared_checks(folder)?;
    if !d.checked.problems.is_empty() {
        return Err(SeamError::Problems(d.checked.problems.iter().map(problem_from_checks).collect()));
    }
    let store = receipts::open_store(&d.top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    let mut refused: Vec<_> = store
        .refused_files()
        .iter()
        .filter(|e| !matches!(e, receipts::ReceiptFileError::Io { .. }))
        .map(|e| problem_from_refused(&d.top, e))
        .collect();
    if !refused.is_empty() {
        refused.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
        return Err(SeamError::Problems(refused.iter().map(problem_from_checks).collect()));
    }
    let reader = DiskReader { top: d.top.clone(), paths: d.paths.clone() };
    let cover = |c: &checks::Check| selection_cover(c, &reader);
    let index = index_paths(&d);
    let selected = select_checks(&d.checked.checks, &args.selectors, args.level.as_deref(), &index, &cover);
    if selected.is_empty() {
        return Ok(Vec::new());
    }
    let refused = store.refused_copies();
    let check_index = checks::CheckIndex::new(&d.files);
    let read = (seams.read_folder)(&d.top);
    if read.as_ref().is_err_and(|why| absent_listing_failed(why)) && jj_missing(&d.top) {
        return Err(SeamError::NotAvailable { tool: "jj".into() });
    }
    let disputed_tests = |dispute: &receipts::Dispute| store.disputed_tests_in_folder(dispute);
    let read_full = |path: &Path| receipts::read_full_receipt_file(path);
    let now = receipts::now_ms();
    let tool_versions = |c: &checks::Check| (seams.tool_versions)(c, &d.top);
    let versions = shared_versions(&tool_versions);
    Ok(selected
        .into_iter()
        .map(|c| {
            let once = receipt_read_once(&read_full);
            let files = |stood: &receipts::StoredReceipt| {
                let folder = store.receipt_folder(stood);
                let full = once(&folder.join(format!("{}.json", stood.receipt.id)));
                stood_files(full, &stood.receipt.id, &|| receipts::receipt_files(&folder, &stood.receipt.id))
            };
            let hash = read.as_ref().map_err(Clone::clone).and_then(|f| runners::covered_hash_and_package_in(f, c));
            let narrowing = narrowing_for(c, &versions, !args.anywhere, args.max_age_ms, args.flaky_ok, now);
            let hash = hash.as_ref().map(|(hash, package)| (hash.as_str(), package.as_slice())).map_err(String::as_str);
            let platforms = receipts::check_rules_of(c).platforms;
            let stored = store.receipts(&c.id);
            let (kept, mut notes) = without_bad_store_copies(stored.clone(), &files);
            let dropped: Vec<String> =
                stored.into_iter().filter(|s| !kept.contains(s)).map(|s| s.receipt.id).collect();
            notes.extend(refused_notes(&refused, &c.id, &dropped));
            let candidates = receipts::narrowed_for_platforms(&kept, &narrowing, &platforms);
            let anywhere =
                |_: &checks::Check| receipts::narrowed_candidates(&kept, &receipts::Narrowing::default());
            // Built per check: `StatusReads` holds one lifetime, which `kept` bounds.
            let entries = || read.as_ref().map(runners::FolderRead::entries).map_err(Clone::clone);
            let reads = StatusReads {
                disputed_tests: &disputed_tests,
                entries: &entries,
                files: &files,
                digest: seams.entry_digest,
                anywhere: &anywhere,
            };
            let report = check_status(c, &check_index, check_base(c), hash, &candidates, &narrowing, &reads);
            let mut report = with_receipt_parts(report, &|id| {
                let stored = store.receipt(id)?;
                once(&store.receipt_folder(&stored).join(format!("{id}.json"))).ok()
            });
            report.notes.extend(notes);
            report
        })
        .collect())
}
