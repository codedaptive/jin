//! `plan_install`: what `tensile install` will place, link and wire, from the host and the flags.

use std::path::{Path, PathBuf};

use super::bin_on_path;
use crate::args::InstallArgs;
use crate::install::{Harness, InstallHost, InstallPaths, InstallPlan};

/// The plan for `host`. Placement: none with `--no-place` or when the running binary is under a package-manager
/// prefix (each a note), none when it already is the placed binary; else copy it to `.local/bin/tensile`. The `tn`
/// link points at the placed binary when there is one, else at the running binary. `tn_owner`, another program
/// that answers to `tn` on PATH: no link, with a note naming it and `--short-name`; with `--short-name`, the link
/// anyway, noted. Skills: each target's skill file under HOME, or under `host.cwd` with `--location local`. A
/// note when something goes into `.local/bin` and that folder is not on `host.path_var` (never on it when PATH is
/// unset).
pub(crate) fn plan_install(
    args: &InstallArgs,
    host: &InstallHost,
    targets: &[Harness],
    tn_owner: Option<&Path>,
) -> InstallPlan {
    let paths = InstallPaths::under(&host.home);
    let mut notes = Vec::new();
    let place = placement(args, host, &paths, &mut notes);
    let target = if place.is_some() || host.exe == paths.binary { paths.binary.clone() } else { host.exe.clone() };
    let link = match tn_owner {
        Some(owner) if !args.short_name => {
            notes.push(format!(
                "tn not linked: {} is already tn on PATH; run tensile install --short-name to link it anyway",
                owner.display()
            ));
            None
        }
        Some(owner) => {
            notes.push(format!("tn linked with --short-name, though {} is also tn on PATH", owner.display()));
            Some((paths.link.clone(), target))
        }
        None => Some((paths.link.clone(), target)),
    };
    if (place.is_some() || link.is_some()) && !bin_on_path(host.path_var.as_deref(), &paths.bin_dir) {
        notes.push(format!("{} is not on PATH; add it to run tensile and tn by name", paths.bin_dir.display()));
    }
    let base = if args.local { &host.cwd } else { &host.home };
    let skills = targets.iter().map(|harness| harness.skill_file(base)).collect();
    InstallPlan { place, link, skills, notes }
}

/// Where to copy the running binary, or `None` with the reason noted (nothing is noted when it is already there).
fn placement(args: &InstallArgs, host: &InstallHost, paths: &InstallPaths, notes: &mut Vec<String>) -> Option<PathBuf> {
    if args.no_place {
        notes.push(format!("--no-place: tensile not copied; tn points at {}", host.exe.display()));
        return None;
    }
    if let Some(prefix) = host.prefixes.iter().find(|prefix| host.exe.starts_with(prefix)) {
        notes.push(format!(
            "tensile not copied: {} is under {}, which a package manager owns",
            host.exe.display(),
            prefix.display()
        ));
        return None;
    }
    (host.exe != paths.binary).then(|| paths.binary.clone())
}
