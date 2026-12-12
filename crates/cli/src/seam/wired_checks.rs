use super::checks_answer::checks_answer;
use super::glob_notes::glob_notes;
use super::glob_problems::glob_problems;
use super::jj_missing::jj_missing;
use super::problem_from_checks::problem_from_checks;
use super::problem_from_run_log::problem_from_run_log;
use super::read_declared::read_declared;
use super::run_log_union_note::run_log_union_note;
use super::signature_problems::signature_problems;
use super::store_mode::store_mode;
use super::SeamError;
use crate::proof::problem_from_refused;
use crate::report::CheckReport;
use receipts::ReceiptFileError;
use std::cell::OnceCell;
use std::path::Path;

pub(super) fn wired_checks(folder: &Path) -> Result<(Vec<CheckReport>, Vec<String>), SeamError> {
    let mut d = read_declared(folder)?;
    let heads = receipts::read_directory_heads(&d.top);
    let (unreadable, refused): (Vec<_>, Vec<_>) =
        heads.refused.into_iter().partition(|e| matches!(e, ReceiptFileError::Io { .. }));
    d.checked.problems.extend(refused.iter().map(|e| problem_from_refused(&d.top, e)));
    d.checked.problems.extend(signature_problems(&d.top, &heads.heads));
    let check_index = checks::CheckIndex::new(&d.files);
    let local = matches!(store_mode(&check_index, &d.checked.problems), receipts::ReceiptsMode::Local { .. });
    if local {
        d.checked.problems.extend(receipts::run_log_problems(&d.top).iter().map(|p| problem_from_run_log(&d.top, p)));
    }
    let places: Vec<OnceCell<_>> = d.checked.checks.iter().map(|_| OnceCell::new()).collect();
    d.checked.problems.extend(glob_problems(
        &d.checked.checks,
        &places,
        &check_index,
        &d.paths,
        &d.not_checked_out,
    ));
    d.checked.problems.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
    let unchecked = std::mem::take(&mut d.unchecked);
    let jj_stops = !unchecked.is_empty() && unreadable.is_empty() && jj_missing(&d.top);
    let unreadable: Vec<_> =
        unchecked.into_iter().chain(unreadable.iter().map(|e| problem_from_refused(&d.top, e))).collect();
    if d.checked.problems.is_empty() && !unreadable.is_empty() {
        if jj_stops {
            return Err(SeamError::NotAvailable { tool: "jj".into() });
        }
        return Err(SeamError::Unreadable(unreadable.iter().map(problem_from_checks).collect()));
    }
    d.checked.problems.extend(unreadable);
    let notes = glob_notes(&d.checked.checks, &places, &check_index, &d.paths, &d.not_checked_out);
    let mut reports = checks_answer(&d.checked, &|p| procio::which(p).is_some())?;
    for (report, notes) in reports.iter_mut().zip(notes) {
        report.notes = notes;
    }
    let mut reply_notes = Vec::new();
    if local {
        let text = std::fs::read_to_string(d.top.join(".gitattributes")).ok();
        let target = d.checked.checks.iter().zip(&mut reports)
            .find(|(check, _)| check.file == "jin.toml")
            .map_or(&mut reply_notes, |(_, report)| &mut report.notes);
        target.extend(run_log_union_note(text.as_deref()));
    }
    Ok((reports, reply_notes))
}
