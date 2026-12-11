//! wired_init: `ccjin init` through git and the checks and runners crates: the top jin.toml kept, or one proposed
//! from the build files and, unless `--no-learn`, learned from a learning run of each check it proposes;
//! validation/jin/ and the .gitattributes line for receipts, `validation/jin/** -diff merge=binary`.
//! No sibling unit test: it writes files, runs git and starts programs. The ZITs integration::init_verb_tests and
//! integration::left_out_check_file_tests cover it.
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
use super::untracked_text::untracked_text;
use super::with_receipts_line::with_receipts_line;
use super::{CheckFileOutcome, GitattributesLine, InitOutcome, SeamError};
use ccvcslib::{GitVcs, Vcs};
use checks::{Proposal, Shape};
use std::collections::{BTreeMap, HashSet};
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// Sets up the repository holding `folder` for ccjin. The top jin.toml is kept, never written over, when it is on
/// disk (any kind of entry) or the sparse patterns leave it out (`kept_check_file`); a deleted one, or none, is
/// proposed (`propose`). A jin.toml git tracks that is not on disk while the absent paths cannot be listed writes
/// nothing: not available jj (exit 3) when jj is missing in a jj folder (`jj_missing`), else broken (exit 5); the
/// propose path refuses through `declared_checks`: problems in the check files read (exit 2) first, then those two.
/// Then validation/jin/ is made (`make_folder`) and the receipts line put in the top .gitattributes (`add_line`).
/// Every error of the proposal returns before anything is written, and one found in the first draft before anything
/// is run.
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
    Ok(InitOutcome {
        check_file,
        made_folder: make_folder(&top)?,
        gitattributes: add_line(&top)?,
        ran_in: asked_folder(folder, &top),
    })
}

/// The proposal for `top` from the files git sees (`checked_out`, the tracked files checked out, and the untracked
/// files not ignored), checked beside the tracked check files of the repository holding `folder`, and written when it
/// reads cleanly. A path git gives that is not UTF-8 cannot be named to the checks crate, so it is not seen.
/// Without `learn` the draft is written and nothing is run. With it, each drafted check is run once, and on macOS a
/// cargo build once more as spec s8 says (`learn_proposal`); when any run read paths its cover leaves out, the
/// proposal is made again with them as those checks' `also`, checked again beside the check files, and that text is
/// written. The notes of the runs go with the written file either way.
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

/// The checks crate's proposal from `reader` and its checks' `also`; a read failure is a broken run, else no proposal.
fn proposed(reader: &DiskReader, also: &BTreeMap<String, Vec<String>>) -> Result<Proposal, SeamError> {
    checks::propose_check_file_with_also(reader, also).map_err(|e| {
        if e.is_read_failure() { SeamError::Broke(e.to_string()) } else { SeamError::NoProposal(e.to_string()) }
    })
}

/// Writes `text` as a new top jin.toml, never over one: a jin.toml made since ccjin looked (the learning runs
/// included) is kept and taken as untracked, since it appeared after ccjin found none at the top. `notes` are the
/// learning runs' notes, given with the written file.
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

/// Makes validation/jin/ with an empty .gitkeep, so git keeps it, when it is missing or holds no entry; whether it did.
fn make_folder(top: &Path) -> Result<bool, SeamError> {
    let dir = top.join("validation/jin");
    if std::fs::read_dir(&dir).is_ok_and(|mut entries| entries.next().is_some()) {
        return Ok(false);
    }
    std::fs::create_dir_all(&dir).map_err(|e| cannot("make validation/jin/", &e))?;
    std::fs::write(dir.join(".gitkeep"), "").map_err(|e| cannot("write validation/jin/.gitkeep", &e))?;
    Ok(true)
}

/// Puts `validation/jin/** -diff merge=binary` in the top .gitattributes (`with_receipts_line`): in place of the
/// first `validation/jin/** -diff` line, else added last, the file made when missing; writes nothing when a line
/// equals it already. What it did.
fn add_line(top: &Path) -> Result<GitattributesLine, SeamError> {
    let path = top.join(".gitattributes");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(cannot("read .gitattributes", &e)),
    };
    let Some((new, done)) = with_receipts_line(text.as_deref()) else {
        return Ok(GitattributesLine::There);
    };
    std::fs::write(&path, new).map_err(|e| cannot("write .gitattributes", &e))?;
    Ok(done)
}

/// A broken run: ccjin could not do `what` on the disk, for the reason `e` gives.
fn cannot(what: &str, e: &std::io::Error) -> SeamError {
    SeamError::Broke(format!("could not {what}: {e}"))
}
