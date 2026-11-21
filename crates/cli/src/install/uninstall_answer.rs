//! `uninstall_answer`: `tensile uninstall` from the install record to its answer.
//!
//! No sibling ZUT: it removes from the disk, which a unit test may not (rule 11), so the ZIT install_verb_tests.rs
//! proves it on a temporary HOME. The removal order (uninstall_order) and its text (install_reply,
//! leftover_folders_next) have their own ZUTs.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::install_reply::install_reply;
use super::leftover_folders_next::leftover_folders_next;
use super::{apply_uninstall, parse_record, read_record_text, uninstall_order, InstallHost, InstallPaths, RecordEntry};
use crate::args::UninstallArgs;
use crate::exit::ExitStatus;
use crate::verbs::Answer;

/// The next step while the record is still there to uninstall again from.
const AGAIN: &str = "fix the cause above and run tensile uninstall again";

/// Removes what the record at `.local/state/tensile/installed` names (`apply_uninstall`: files by path, the `tn`
/// link only while it still points where install pointed it, folders install made once they are empty), one line per
/// removal, all on stdout with the next step last (`install_reply`; under `--json` one object whose `removed` is
/// each path removed, in order), in `uninstall_order`'s two stages. The first removes the files, the link, the
/// folders that do not hold the record and then the record itself: a failure there leaves the record, and the next
/// step is to run uninstall again. The second removes the folders that hold the record: a failure there comes after
/// the record is gone, and the next step (`leftover_folders_next`) names every folder of this stage still there,
/// else the state folder, to remove by hand only if it is empty. A folder that still holds something (the savings
/// log in the state folder) stays. No record: nothing is removed, a line says so, exit 0. The record is read through
/// `read_record_text`, so anything at its path that is not a plain file is refused and nothing is removed. Exit 0
/// when done; 5 when the record is refused or cannot be read or a removal fails.
pub fn uninstall_answer(args: &UninstallArgs, host: &InstallHost) -> Answer {
    let paths = InstallPaths::under(&host.home);
    let mut lines = Vec::new();
    let mut removed = Vec::new();
    let reply = |lines: &[String], removed: &[PathBuf], status: ExitStatus, next: &str| {
        install_reply("uninstall", args.json, lines, "removed", removed, status, next)
    };
    let text = match read_record_text(&paths.record) {
        Ok(Some(text)) => text,
        Ok(None) => {
            lines.push(format!("nothing to remove: no install record at {}", paths.record.display()));
            return reply(&lines, &removed, ExitStatus::Proven, "nothing to do");
        }
        Err(e) => {
            lines.push(cannot(&e.to_string()));
            return reply(&lines, &removed, ExitStatus::Broke, AGAIN);
        }
    };
    let (first, second) = uninstall_order(&parse_record(&text), &paths.record);
    if let Err(e) = apply_uninstall(&first, &mut lines, &mut removed) {
        lines.push(cannot(&e.to_string()));
        return reply(&lines, &removed, ExitStatus::Broke, AGAIN);
    }
    let Err(e) = apply_uninstall(&second, &mut lines, &mut removed) else {
        return reply(&lines, &removed, ExitStatus::Proven, "tensile install puts it back");
    };
    let mut left = left_folders(&second);
    if left.is_empty() {
        left.push(paths.state_dir.as_path());
    }
    lines.push(cannot(&e.to_string()));
    reply(&lines, &removed, ExitStatus::Broke, &leftover_folders_next(&left))
}

/// Every folder of the second stage still there, in `second`'s order (deepest first). A folder counts as left unless
/// `fs::symlink_metadata` says it is not found: one whose state cannot be read is still named, since it may be there.
fn left_folders(second: &[RecordEntry]) -> Vec<&Path> {
    second
        .iter()
        .filter_map(|entry| match entry {
            RecordEntry::Dir(dir) => Some(dir.as_path()),
            _ => None,
        })
        .filter(|dir| !matches!(fs::symlink_metadata(dir), Err(e) if e.kind() == ErrorKind::NotFound))
        .collect()
}

/// `tn: cannot uninstall: <what>`.
fn cannot(what: &str) -> String {
    format!("tn: cannot uninstall: {what}")
}
