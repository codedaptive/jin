use std::path::{Path, PathBuf};

use super::unrecordable_path;
use crate::install::InstallPlan;

const RECORD: &str = "/h/.local/state/ccjin/installed";

fn plan(place: &str, skills: &[&str]) -> InstallPlan {
    InstallPlan {
        place: Some(PathBuf::from(place)),
        skills: skills.iter().map(PathBuf::from).collect(),
        notes: vec!["a note\nwith a line break is not a path".to_string()],
    }
}

#[test]
fn the_first_unfit_path_in_order_or_none() {
    let empty = InstallPlan { place: None, skills: vec![], notes: vec![] };
    let rows = [
        (plan("/h/bin/ccjin", &["/h/.claude/skills/ccjin/SKILL.md"]), RECORD, None),
        (empty, RECORD, None),
        (plan("/h/bin/ccjin", &[]), "/h\n/installed", Some("/h\n/installed")),
        (plan("/h\nfile /victim/ccjin", &[]), RECORD, Some("/h\nfile /victim/ccjin")),
        (plan("/h/bin/cc\rjin", &[]), RECORD, Some("/h/bin/cc\rjin")),
        (plan("/h/bin/ccjin", &["/h/a/SKILL.md", "/p\nq/SKILL.md"]), RECORD, Some("/p\nq/SKILL.md")),
        (plan("/h/b\nin/ccjin", &["/p\nq/SKILL.md"]), "/s\r/installed", Some("/s\r/installed")),
        (plan("/h/b\nin/ccjin", &["/p\nq/SKILL.md"]), RECORD, Some("/h/b\nin/ccjin")),
        (plan("/h/my bin/cc\tjin", &["/h/s\u{b}/SKILL.md", "/h/\u{1}/SKILL.md"]), RECORD, None),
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
    let mut p = plan("/h/bin/ccjin", &[]);
    p.place = Some(lossy.clone());
    assert_eq!(unrecordable_path(&p, Path::new(RECORD)), Some(lossy.clone()));
    let clean = plan("/h/bin/ccjin", &[]);
    assert_eq!(unrecordable_path(&clean, &lossy), Some(lossy.clone()));
}
