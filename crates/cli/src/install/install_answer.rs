//! `install_answer`: `tensile install` from the flags and the host to its answer.
//!
//! No sibling ZUT: it reads and writes the disk, which a unit test may not (rule 11), so the ZIT
//! install_verb_tests.rs proves it on a temporary HOME. Its decisions (plan/) and its text (install_reply,
//! unrecorded_next) have their own ZUTs.

use std::io;
use std::path::{Path, PathBuf};

use super::install_reply::install_reply;
use super::unrecorded_next::unrecorded_next;
use super::{
    apply_install, bin_on_path, choose_targets, detect_harnesses, make_dirs, parse_record, plan_install,
    read_record_text, record_text, tn_owner, unrecordable_path, write_through_temp, Harness, InstallHost,
    InstallPaths, InstallPlan, RecordEntry,
};
use crate::args::InstallArgs;
use crate::exit::ExitStatus;
use crate::verbs::Answer;

/// The next step when the record cannot be read, before any step.
const UNREAD: &str = "fix the cause above and run tensile install again; nothing was placed";

/// The next step after a disk step fails and the record holding what was placed is written.
const AGAIN: &str = "fix the cause above and run tensile install again; tensile uninstall removes what was placed";

/// Chooses the harnesses to wire (`pick` asks at a terminal, never under `--json`), plans the install, and carries
/// it out: the plan's notes, then one line per step, all on stdout with the next step last (`install_reply`; under
/// `--json` one object whose `placed` is each path this run recorded, in order). A path to place or record that the
/// record cannot hold (`unrecordable_path`) is refused before any write, exit 2. The record at
/// `.local/state/tensile/installed` is read before any step, so anything there that is not a plain file refuses the
/// install with nothing placed, exit 5. The record then gains what this run placed, merged with what an earlier
/// install recorded, and is written even when a step fails, so uninstall still finds everything placed; when that
/// write fails the record on disk is left as it was and the next step names what this run added that it does not
/// (`unrecorded_next`). A failed disk step or record write exits 5; else 0, skips included. On 0 the next step is
/// `tn help` when this run linked `tn`, else `tensile help`, after adding `.local/bin` to PATH when it is not there.
pub fn install_answer(
    args: &InstallArgs,
    host: &InstallHost,
    pick: &mut dyn FnMut(&[Harness]) -> Vec<Harness>,
) -> Answer {
    let paths = InstallPaths::under(&host.home);
    let detected = detect_harnesses(&host.home);
    let (targets, mut lines) = choose_targets(args, &detected, host.interactive && !args.json, pick);
    let owner = tn_owner(host.path_var.as_deref(), &host.cwd, &paths.link, &[host.exe.clone(), paths.binary.clone()]);
    let plan = plan_install(args, host, &targets, owner.as_deref());
    let reply = |lines: &[String], placed: &[RecordEntry], status: ExitStatus, next: &str| {
        let placed: Vec<PathBuf> = placed.iter().map(entry_path).collect();
        install_reply("install", args.json, lines, "placed", &placed, status, next)
    };
    if let Some(path) = unrecordable_path(&plan, &paths.record) {
        let what = format!(
            "the path {path:?} is not valid UTF-8 or holds a newline, carriage return or tab, which the install record \
             cannot hold"
        );
        let fix = "use a HOME, project folder and binary path that are valid UTF-8 with no newline, carriage return \
                   or tab, then run tensile install again";
        return reply(&[cannot(&what)], &[], ExitStatus::Usage, fix);
    }
    lines.extend(plan.notes.iter().cloned());
    let mut placed = match read_record(&paths.record) {
        Ok(placed) => placed,
        Err(e) => {
            lines.push(cannot(&e.to_string()));
            return reply(&lines, &[], ExitStatus::Broke, UNREAD);
        }
    };
    let earlier = placed.clone();
    let applied = make_dirs(&paths.state_dir, &mut placed)
        .and_then(|()| apply_install(&plan, &host.exe, &mut placed, &mut lines));
    let written = write_through_temp(&paths.record, &mut record_text(&placed).as_bytes(), false);
    let this_run = &placed[earlier.len()..];
    let (e, next) = match (applied, written) {
        (Ok(()), Ok(())) => {
            return reply(&lines, this_run, ExitStatus::Proven, &done_next(&plan, host, &paths, this_run))
        }
        (Err(e), Ok(())) => (e, AGAIN.to_string()),
        (Err(e), Err(_)) | (Ok(()), Err(e)) => (e, unrecorded_next(&earlier, &placed)),
    };
    lines.push(cannot(&e.to_string()));
    reply(&lines, this_run, ExitStatus::Broke, &next)
}

/// The entries of the record at `record`; none when there is no record yet.
fn read_record(record: &Path) -> io::Result<Vec<RecordEntry>> {
    Ok(read_record_text(record)?.map_or_else(Vec::new, |text| parse_record(&text)))
}

/// The path an entry names: a link by its link path.
fn entry_path(entry: &RecordEntry) -> PathBuf {
    match entry {
        RecordEntry::File(path) | RecordEntry::Dir(path) | RecordEntry::Link(path, _) => path.clone(),
    }
}

/// `tn: cannot install: <what>`.
fn cannot(what: &str) -> String {
    format!("tn: cannot install: {what}")
}

/// The next step after a whole install: `tn help` when this run linked `tn`, else `tensile help`; first adding
/// `.local/bin` to PATH when something went there and it is not on PATH.
fn done_next(plan: &InstallPlan, host: &InstallHost, paths: &InstallPaths, this_run: &[RecordEntry]) -> String {
    let linked = this_run.iter().any(|entry| matches!(entry, RecordEntry::Link(link, _) if *link == paths.link));
    let help = if linked { "tn help" } else { "tensile help" };
    if (plan.place.is_some() || plan.link.is_some()) && !bin_on_path(host.path_var.as_deref(), &paths.bin_dir) {
        return format!("add {} to PATH, then run: {help}", paths.bin_dir.display());
    }
    help.to_string()
}
