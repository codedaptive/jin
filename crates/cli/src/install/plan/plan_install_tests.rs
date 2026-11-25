use std::ffi::OsString;
use std::path::PathBuf;

use super::plan_install;
use crate::args::InstallArgs;
use crate::install::{Harness, InstallHost, InstallPlan};

// The bin folder as plan_install names it: HOME joined with `.local` and `bin` by the platform's separator.
#[cfg(windows)]
const OFF_PATH: &str = "/home/ann\\.local\\bin is not on PATH; add it to run ccjin by name";
#[cfg(not(windows))]
const OFF_PATH: &str = "/home/ann/.local/bin is not on PATH; add it to run ccjin by name";

fn host() -> InstallHost {
    InstallHost {
        home: PathBuf::from("/home/ann"),
        path_var: Some(std::env::join_paths(["/usr/bin", "/home/ann/.local/bin"]).unwrap()),
        exe: PathBuf::from("/tmp/dl/ccjin"),
        cwd: PathBuf::from("/work/project"),
        prefixes: vec![PathBuf::from("/opt/homebrew"), PathBuf::from("/usr/local")],
        interactive: false,
    }
}

fn p(path: &str) -> PathBuf {
    PathBuf::from(path)
}

fn plan(place: Option<&str>, notes: &[&str]) -> InstallPlan {
    InstallPlan { place: place.map(p), skills: vec![], notes: notes.iter().map(|note| note.to_string()).collect() }
}

#[test]
fn placement_and_notes_by_host_and_flags() {
    const PLACED: &str = "/home/ann/.local/bin/ccjin";
    let no_place = InstallArgs { no_place: true, ..Default::default() };
    let plain = InstallArgs::default();
    let off_path = InstallHost { path_var: Some(OsString::from("/usr/bin")), ..host() };
    let rows = [
        (&plain, host(), plan(Some(PLACED), &[])),
        (
            &plain,
            InstallHost { exe: p("/opt/homebrew/bin/ccjin"), ..host() },
            plan(
                None,
                &["ccjin not copied: /opt/homebrew/bin/ccjin is under /opt/homebrew, which a package manager owns"],
            ),
        ),
        (&plain, InstallHost { exe: p("/usr/localtools/ccjin"), ..host() }, plan(Some(PLACED), &[])),
        (&no_place, host(), plan(None, &["--no-place: ccjin not copied; it stays at /tmp/dl/ccjin"])),
        (&no_place, off_path.clone(), plan(None, &["--no-place: ccjin not copied; it stays at /tmp/dl/ccjin"])),
        (&plain, InstallHost { exe: p(PLACED), ..host() }, plan(None, &[])),
        (&plain, InstallHost { exe: p(PLACED), ..off_path.clone() }, plan(None, &[OFF_PATH])),
        (&plain, off_path, plan(Some(PLACED), &[OFF_PATH])),
        (&plain, InstallHost { path_var: None, ..host() }, plan(Some(PLACED), &[OFF_PATH])),
    ];
    for (i, (args, host, want)) in rows.into_iter().enumerate() {
        assert_eq!(plan_install(args, &host, &[]), want, "row {i}");
    }
}

#[test]
fn skills_go_under_home_or_under_the_project_with_local() {
    let targets = [Harness::Claude, Harness::Cursor];
    let home = plan_install(&InstallArgs::default(), &host(), &targets);
    assert_eq!(
        home.skills,
        vec![p("/home/ann/.claude/skills/ccjin/SKILL.md"), p("/home/ann/.cursor/skills/ccjin/SKILL.md")]
    );
    let args = InstallArgs { local: true, ..Default::default() };
    let local = plan_install(&args, &host(), &[Harness::Claude]);
    assert_eq!(local.skills, vec![p("/work/project/.claude/skills/ccjin/SKILL.md")]);
}
