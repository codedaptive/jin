use std::path::{Path, PathBuf};

use super::unrecordable_path;
use crate::install::InstallPlan;

const RECORD: &str = "/h/.local/state/tensile/installed";

fn plan(place: &str, link: (&str, &str), skills: &[&str]) -> InstallPlan {
    InstallPlan {
        place: Some(PathBuf::from(place)),
        link: Some((PathBuf::from(link.0), PathBuf::from(link.1))),
        skills: skills.iter().map(PathBuf::from).collect(),
        notes: vec!["a note\twith a tab is not a path".to_string()],
    }
}

const LINK: (&str, &str) = ("/h/bin/tn", "/h/bin/tensile");

#[test]
fn the_first_unfit_path_in_order_or_none() {
    let empty = InstallPlan { place: None, link: None, skills: vec![], notes: vec![] };
    let rows = [
        (plan("/h/bin/tensile", LINK, &["/h/.claude/skills/tensile/SKILL.md"]), RECORD, None),
        (empty, RECORD, None),
        (plan("/h/bin/tensile", LINK, &[]), "/h\n/installed", Some("/h\n/installed")),
        (plan("/h\nfile /victim/tensile", LINK, &[]), RECORD, Some("/h\nfile /victim/tensile")),
        (plan("/h/bin/tensile", ("/h/b\tin/tn", "/h/bin/tensile"), &[]), RECORD, Some("/h/b\tin/tn")),
        (plan("/h/bin/tensile", ("/h/bin/tn", "/h/bin/ten\rsile"), &[]), RECORD, Some("/h/bin/ten\rsile")),
        (plan("/h/bin/tensile", LINK, &["/h/a/SKILL.md", "/p\nq/SKILL.md"]), RECORD, Some("/p\nq/SKILL.md")),
        (plan("/h/b\tin/tensile", LINK, &["/p\nq/SKILL.md"]), "/s\r/installed", Some("/s\r/installed")),
        (plan("/h/b\tin/tensile", LINK, &["/p\nq/SKILL.md"]), RECORD, Some("/h/b\tin/tensile")),
        (plan("/h/my bin/tensile", ("/h/bin/tn", "/h/bin/te\u{1}n"), &["/h/s\u{b}/SKILL.md"]), RECORD, None),
    ];
    for (i, (plan, record, want)) in rows.into_iter().enumerate() {
        assert_eq!(unrecordable_path(&plan, Path::new(record)), want.map(PathBuf::from), "row {i}");
    }
}

#[cfg(unix)]
#[test]
fn a_path_that_is_not_utf8_is_found() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let lossy = PathBuf::from(OsStr::from_bytes(b"/h/\xff"));
    let mut p = plan("/h/bin/tensile", LINK, &[]);
    p.place = Some(lossy.clone());
    assert_eq!(unrecordable_path(&p, Path::new(RECORD)), Some(lossy.clone()));
    let clean = plan("/h/bin/tensile", LINK, &[]);
    assert_eq!(unrecordable_path(&clean, &lossy), Some(lossy.clone()));
}
