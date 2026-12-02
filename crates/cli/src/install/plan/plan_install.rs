//! `plan_install`: what `ccjin install` will place and wire, from the host and the flags.

use std::path::PathBuf;

use super::bin_on_path;
use crate::args::InstallArgs;
use crate::install::{Harness, InstallHost, InstallPaths, InstallPlan};

/// The plan for `host`. Placement: none with `--no-place` or when the running binary is under a package-manager
/// prefix (each a note), none when it already is the placed binary; else copy it to `.local/bin/ccjin`. Skills: each
/// target's skill file under HOME, or under `host.cwd` with `--location local`. A note when the binary goes into
/// `.local/bin`, or the running binary already is `.local/bin/ccjin`, and that folder is not on `host.path_var`
/// (never on it when PATH is unset).
pub(crate) fn plan_install(args: &InstallArgs, host: &InstallHost, targets: &[Harness]) -> InstallPlan {
    let paths = InstallPaths::under(&host.home);
    let mut notes = Vec::new();
    let place = placement(args, host, &paths, &mut notes);
    let in_bin = place.is_some() || host.exe == paths.binary;
    if in_bin && !bin_on_path(host.path_var.as_deref(), &paths.bin_dir) {
        notes.push(format!("{} is not on PATH; add it to run ccjin by name", paths.bin_dir.display()));
    }
    let base = if args.local { &host.cwd } else { &host.home };
    let skills = targets.iter().map(|harness| harness.skill_file(base)).collect();
    InstallPlan { place, skills, notes }
}

/// Where to copy the running binary, or `None` with the reason noted (nothing is noted when it is already there).
fn placement(args: &InstallArgs, host: &InstallHost, paths: &InstallPaths, notes: &mut Vec<String>) -> Option<PathBuf> {
    if args.no_place {
        notes.push(format!("--no-place: ccjin not copied; it stays at {}", host.exe.display()));
        return None;
    }
    if let Some(prefix) = host.prefixes.iter().find(|prefix| host.exe.starts_with(prefix)) {
        notes.push(format!(
            "ccjin not copied: {} is under {}, which a package manager owns",
            host.exe.display(),
            prefix.display()
        ));
        return None;
    }
    (host.exe != paths.binary).then(|| paths.binary.clone())
}
