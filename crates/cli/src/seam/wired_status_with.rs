//! wired_status_with: what `ccjin status` answers through the checks, receipts and runners crates (spec s8), with the
//! runners crate's folder read and tool versions and receipts' entry digest taken through `StatusSeams`.
//! No sibling unit test: it reads git and the store; integration/one_folder_read_tests proves it.
use super::caller_env_of::caller_env_of;
use super::check_base::check_base;
use super::declared_checks::declared_checks;
use super::disk_reader::DiskReader;
use super::index_paths::index_paths;
use super::narrowing_for::narrowing_for;
use super::not_receipt_report::not_receipt_report;
use super::not_receipts_of::not_receipts_of;
use super::read_unless_jj_missing::read_unless_jj_missing;
use super::receipt_read_once::receipt_read_once;
use super::refuse_problems::refuse_problems;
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

pub(crate) fn wired_status_with(
    folder: &Path,
    args: &StatusArgs,
    seams: &StatusSeams<'_>,
) -> Result<Vec<CheckReport>, SeamError> {
    let d = declared_checks(folder)?;
    refuse_problems(&d.checked)?;
    let store = receipts::open_store(&d.top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    let reader = DiskReader { top: d.top.clone(), paths: d.paths.clone() };
    let cover = |c: &checks::Check| selection_cover(c, &reader);
    let index = index_paths(&d);
    let selected = select_checks(&d.checked.checks, &args.selectors, args.level.as_deref(), &index, &cover);
    if selected.is_empty() {
        return Ok(Vec::new());
    }
    let refused = store.refused_copies();
    let refused_files = store.refused_files();
    let check_index = checks::CheckIndex::new(&d.files);
    let read = read_unless_jj_missing(&d.top, seams.read_folder)?;
    let disputed_tests = |dispute: &receipts::Dispute| store.disputed_tests_in_folder(dispute);
    let read_full = |path: &Path| receipts::read_full_receipt_file(path);
    let now = receipts::now_ms();
    let tool_versions = |c: &checks::Check| (seams.tool_versions)(c, &d.top);
    let versions = shared_versions(&tool_versions);
    Ok(selected
        .into_iter()
        .map(|c| {
            let not_receipts = not_receipts_of(&refused_files, &c.id);
            if !not_receipts.is_empty() {
                let problems: Vec<_> = not_receipts.into_iter().map(|e| problem_from_refused(&d.top, e)).collect();
                return not_receipt_report(check_base(c), &problems);
            }
            let once = receipt_read_once(&read_full);
            let files = |stood: &receipts::StoredReceipt| {
                let folder = store.receipt_folder(stood);
                let full = once(&folder.join(format!("{}.json", stood.receipt.id)));
                stood_files(full, &stood.receipt.id, &|| receipts::receipt_files(&folder, &stood.receipt.id))
            };
            let hash = read.as_ref().map_err(Clone::clone).and_then(|f| runners::covered_hash_and_package_in(f, c));
            let narrowing = receipts::Narrowing {
                caller_env: (!args.anywhere).then(|| caller_env_of(c)),
                ..narrowing_for(c, &versions, !args.anywhere, args.max_age_ms, args.flaky_ok, now)
            };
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
