use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::plan_install;
use crate::args::InstallArgs;
use crate::install::{Harness, InstallHost, InstallPlan};

// The bin folder as plan_install names it: HOME joined with `.local` and `bin` by the platform's separator.
#[cfg(windows)]
const OFF_PATH: &str = "/home/ann\\.local\\bin is not on PATH; add it to run tensile and tn by name";
#[cfg(not(windows))]
const OFF_PATH: &str = "/home/ann/.local/bin is not on PATH; add it to run tensile and tn by name";

fn host() -> InstallHost {
    InstallHost {
        home: PathBuf::from("/home/ann"),
        path_var: Some(std::env::join_paths(["/usr/bin", "/home/ann/.local/bin"]).unwrap()),
        exe: PathBuf::from("/tmp/dl/tensile"),
        cwd: PathBuf::from("/work/project"),
        prefixes: vec![PathBuf::from("/opt/homebrew"), PathBuf::from("/usr/local")],
        interactive: false,
    }
}

fn p(path: &str) -> PathBuf {
    PathBuf::from(path)
}

fn plan(place: Option<&str>, link_target: Option<&str>, notes: &[&str]) -> InstallPlan {
    InstallPlan {
        place: place.map(p),
        link: link_target.map(|target| (p("/home/ann/.local/bin/tn"), p(target))),
        skills: vec![],
        notes: notes.iter().map(|note| note.to_string()).collect(),
    }
}

#[test]
fn placement_link_and_notes_by_host_and_flags() {
    const PLACED: &str = "/home/ann/.local/bin/tensile";
    let no_place = InstallArgs { no_place: true, ..Default::default() };
    let short = InstallArgs { short_name: true, ..Default::default() };
    let plain = InstallArgs::default();
    let brew = InstallHost { exe: p("/opt/homebrew/bin/tensile"), ..host() };
    let owner = Some(Path::new("/usr/bin/tn"));
    let both = plan(Some(PLACED), Some(PLACED), &[]);
    let off_path = plan(Some(PLACED), Some(PLACED), &[OFF_PATH]);
    let rows = [
        (&plain, host(), None, both.clone()),
        (
            &plain,
            brew,
            None,
            plan(
                None,
                Some("/opt/homebrew/bin/tensile"),
                &["tensile not copied: /opt/homebrew/bin/tensile is under /opt/homebrew, which a package manager owns"],
            ),
        ),
        (&plain, InstallHost { exe: p("/usr/localtools/tensile"), ..host() }, None, both),
        (
            &no_place,
            host(),
            None,
            plan(None, Some("/tmp/dl/tensile"), &["--no-place: tensile not copied; tn points at /tmp/dl/tensile"]),
        ),
        (&plain, InstallHost { exe: p(PLACED), ..host() }, None, plan(None, Some(PLACED), &[])),
        (
            &plain,
            host(),
            owner,
            plan(
                Some(PLACED),
                None,
                &["tn not linked: /usr/bin/tn is already tn on PATH; run tensile install --short-name to link it \
                   anyway"],
            ),
        ),
        (
            &short,
            host(),
            owner,
            plan(Some(PLACED), Some(PLACED), &["tn linked with --short-name, though /usr/bin/tn is also tn on PATH"]),
        ),
        (&plain, InstallHost { path_var: Some(OsString::from("/usr/bin")), ..host() }, None, off_path.clone()),
        (&plain, InstallHost { path_var: None, ..host() }, None, off_path),
    ];
    for (i, (args, host, owner, want)) in rows.into_iter().enumerate() {
        assert_eq!(plan_install(args, &host, &[], owner), want, "row {i}");
    }
}

#[test]
fn nothing_in_the_bin_folder_needs_no_path_note() {
    let host = InstallHost { exe: p("/usr/local/bin/tensile"), path_var: Some(OsString::new()), ..host() };
    let plan = plan_install(&InstallArgs::default(), &host, &[], Some(Path::new("/usr/local/bin/tn")));
    assert_eq!((plan.place, plan.link), (None, None));
    assert!(!plan.notes.iter().any(|note| note.contains("not on PATH")), "{:?}", plan.notes);
}

#[test]
fn skills_go_under_home_or_under_the_project_with_local() {
    let targets = [Harness::Claude, Harness::Cursor];
    let home = plan_install(&InstallArgs::default(), &host(), &targets, None);
    assert_eq!(
        home.skills,
        vec![p("/home/ann/.claude/skills/tensile/SKILL.md"), p("/home/ann/.cursor/skills/tensile/SKILL.md")]
    );
    let args = InstallArgs { local: true, ..Default::default() };
    let local = plan_install(&args, &host(), &[Harness::Claude], None);
    assert_eq!(local.skills, vec![p("/work/project/.claude/skills/tensile/SKILL.md")]);
}
