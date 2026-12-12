use super::add_gitattributes_lines::add_gitattributes_lines;
use super::asked_folder::asked_folder;
use super::checked_out_tracked::checked_out_tracked;
use super::declared_checks::declared_checks;
use super::disk_reader::DiskReader;
use super::jj_missing::jj_missing;
use super::kept_check_file::kept_check_file;
use super::learn_proposal::learn_proposal;
use super::problem_from_checks::problem_from_checks;
use super::proposal_problems::proposal_problems;
use super::seam_error_from_git::seam_error_from_git;
use super::top_store_mode::top_store_mode;
use super::untracked_text::untracked_text;
use super::{CheckFileOutcome, InitOutcome, SeamError};
use ccvcslib::{GitVcs, Vcs};
use checks::{Proposal, Shape};
use std::collections::{BTreeMap, HashSet};
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::Path;

pub(super) fn wired_init(folder: &Path, learn: bool) -> Result<InitOutcome, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let entries = GitVcs::default().tracked_entries(&top).map_err(|e| seam_error_from_git(&e))?;
    let absent = runners::absent_paths(&top);
    let checked_out = checked_out_tracked(&entries, &absent);
    let on_disk = std::fs::symlink_metadata(top.join("jin.toml")).is_ok();
    let tracked_by_git = entries.iter().any(|entry| entry.path == Path::new("jin.toml"));
    let check_file = match kept_check_file(on_disk, &checked_out, &absent, tracked_by_git, jj_missing(&top))? {
        Some(tracked) => CheckFileOutcome::Kept { tracked },
        None => propose(folder, &top, checked_out, learn)?,
    };
    let local = if matches!(check_file, CheckFileOutcome::Kept { .. }) {
        let (mode, problems) = top_store_mode(&top).map_err(|e| cannot("read jin.toml", &e))?;
        if !problems.is_empty() {
            return Err(SeamError::Problems(problems.iter().map(problem_from_checks).collect()));
        }
        matches!(mode, receipts::ReceiptsMode::Local { .. })
    } else {
        false
    };
    let made_folder = make_folder(&top)?;
    let (gitattributes, run_log_line) = add_gitattributes_lines(&top, local)?;
    Ok(InitOutcome {
        check_file,
        made_folder,
        gitattributes,
        run_log_line,
        ran_in: asked_folder(folder, &top),
    })
}

fn propose(folder: &Path, top: &Path, checked_out: Vec<String>, learn: bool) -> Result<CheckFileOutcome, SeamError> {
    let paths: Vec<String> = checked_out.into_iter().chain(untracked_text(top)?).collect();
    let reader = DiskReader { top: top.to_path_buf(), paths: paths.clone() };
    let (shapes, text) = match proposed(&reader, &BTreeMap::new())? {
        Proposal::NoShape { why } => return Ok(CheckFileOutcome::NoShape { why }),
        Proposal::File { shapes, text } => (shapes, text),
    };
    let existing = match declared_checks(folder) {
        Ok(declared) => declared.files,
        Err(SeamError::NoCheckFile { .. }) => Vec::new(),
        Err(e) => return Err(e),
    };
    let in_repo: HashSet<&str> = paths.iter().map(String::as_str).collect();
    let in_repo = |p: &str| in_repo.contains(p);
    let checked = |text: &str| {
        proposal_problems(&existing, text, &in_repo)
            .map_err(|problems| SeamError::Problems(problems.iter().map(problem_from_checks).collect()))
    };
    let ids = checked(&text)?;
    if !learn {
        return write_proposal(top, &text, shapes, ids, Vec::new());
    }
    let (also, notes) = learn_proposal(top, &text, &in_repo)?;
    if also.is_empty() {
        return write_proposal(top, &text, shapes, ids, notes);
    }
    match proposed(&reader, &also)? {
        Proposal::NoShape { why } => Ok(CheckFileOutcome::NoShape { why }),
        Proposal::File { shapes, text } => write_proposal(top, &text, shapes, checked(&text)?, notes),
    }
}

fn proposed(reader: &DiskReader, also: &BTreeMap<String, Vec<String>>) -> Result<Proposal, SeamError> {
    checks::propose_check_file_with_also(reader, also).map_err(|e| {
        if e.is_read_failure() { SeamError::Broke(e.to_string()) } else { SeamError::NoProposal(e.to_string()) }
    })
}

fn write_proposal(
    top: &Path,
    text: &str,
    shapes: Vec<Shape>,
    ids: Vec<String>,
    notes: Vec<String>,
) -> Result<CheckFileOutcome, SeamError> {
    match OpenOptions::new().write(true).create_new(true).open(top.join("jin.toml")) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(CheckFileOutcome::Kept { tracked: false }),
        Err(e) => Err(cannot("write jin.toml", &e)),
        Ok(mut file) => {
            file.write_all(text.as_bytes()).map_err(|e| cannot("write jin.toml", &e))?;
            Ok(CheckFileOutcome::Written { shapes, ids, notes })
        }
    }
}

fn make_folder(top: &Path) -> Result<bool, SeamError> {
    let dir = top.join("validation/jin");
    if std::fs::read_dir(&dir).is_ok_and(|mut entries| entries.next().is_some()) {
        return Ok(false);
    }
    std::fs::create_dir_all(&dir).map_err(|e| cannot("make validation/jin/", &e))?;
    std::fs::write(dir.join(".gitkeep"), "").map_err(|e| cannot("write validation/jin/.gitkeep", &e))?;
    Ok(true)
}

fn cannot(what: &str, e: &std::io::Error) -> SeamError {
    SeamError::Broke(format!("could not {what}: {e}"))
}
