//! `apply_install`: carries out an install plan on the disk: the binary and the skill files.
//!
//! No sibling ZUT: it writes to the disk, which a unit test may not (rule 11), so the ZIT install_verb_tests.rs
//! proves it on a temporary HOME.

use std::fs::{self, File};
use std::io;
use std::path::Path;

use super::make_dirs::make_dirs;
use super::write_through_temp::write_through_temp;
use crate::install::{InstallPlan, RecordEntry, SKILL_TEXT};

/// Copies `exe` to `plan.place` and writes `SKILL_TEXT` to each skill file, making missing folders first. `placed`
/// comes in as the earlier install's record: anything at the binary path or a skill path that it does not name as
/// `RecordEntry::File` is not ccjin's, so it is kept untouched and not recorded, with a line `kept <path>: ...`; at
/// the binary path, a link that resolves to `exe` (the curl installer's) and that the record does not name is kept
/// the same way, its line saying it links to this ccjin, and the skills are still wired. A path the record names is
/// replaced, a link included (a reinstall). The binary and each skill file are written through `write_through_temp`,
/// so a path is never left half-written, and each goes on `placed` right after its rename. Each folder created goes
/// on `placed` as soon as it exists, so the record is right even when a later step fails. Each step done is a line
/// pushed on `lines`.
pub(crate) fn apply_install(
    plan: &InstallPlan,
    exe: &Path,
    placed: &mut Vec<RecordEntry>,
    lines: &mut Vec<String>,
) -> io::Result<()> {
    if let Some(place) = &plan.place {
        make_parent(place, placed)?;
        let recorded = placed.contains(&RecordEntry::File(place.clone()));
        if recorded || (!kept_link_to_exe(place, exe, lines)? && !kept_foreign(place, placed, lines)?) {
            write_through_temp(place, &mut File::open(exe)?, true)?;
            placed.push(RecordEntry::File(place.clone()));
            lines.push(format!("placed {}", place.display()));
        }
    }
    for skill in &plan.skills {
        make_parent(skill, placed)?;
        if kept_foreign(skill, placed, lines)? {
            continue;
        }
        write_through_temp(skill, &mut SKILL_TEXT.as_bytes(), false)?;
        placed.push(RecordEntry::File(skill.clone()));
        lines.push(format!("wired skill {}", skill.display()));
    }
    Ok(())
}

/// `make_dirs` on the folder holding `path`.
fn make_parent(path: &Path, placed: &mut Vec<RecordEntry>) -> io::Result<()> {
    match path.parent() {
        Some(parent) => make_dirs(parent, placed),
        None => Ok(()),
    }
}

/// True when `place` is a link that resolves to the same file as `exe`; it is kept, and a line says so. Both sides
/// are resolved, since either may sit under a linked folder (macOS's `/var` is `/private/var`). A dangling link is
/// not one: `kept_foreign` answers for it.
fn kept_link_to_exe(place: &Path, exe: &Path, lines: &mut Vec<String>) -> io::Result<bool> {
    let is_link = fs::symlink_metadata(place).is_ok_and(|m| m.file_type().is_symlink());
    if !is_link || fs::canonicalize(place).ok() != Some(fs::canonicalize(exe)?) {
        return Ok(false);
    }
    lines.push(format!("kept {}: it links to this ccjin", place.display()));
    Ok(true)
}

/// True when something is at `path` (a link is not followed) that `placed` does not name as a file install placed;
/// it is kept, and a line says so.
fn kept_foreign(path: &Path, placed: &[RecordEntry], lines: &mut Vec<String>) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
        Ok(_) if placed.contains(&RecordEntry::File(path.to_path_buf())) => Ok(false),
        Ok(_) => {
            lines.push(format!(
                "kept {}: it was not placed by ccjin install; move it away and run ccjin install again",
                path.display()
            ));
            Ok(true)
        }
    }
}
