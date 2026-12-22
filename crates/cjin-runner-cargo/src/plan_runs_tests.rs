// codechi:test zut
use super::{fixed_size, record_split};
use std::ffi::OsStr;

#[test]
fn record_split_keeps_the_first_note_per_file() {
    for (label, prior, inserted) in [
        ("empty", None, true),
        ("same file", Some("a.rs: 9 tests ran as 3 runs."), false),
        ("other file", Some("a.rs.bak: 9 tests ran as 3 runs."), true),
    ] {
        let mut notes = prior.into_iter().map(String::from).collect();
        record_split(&mut notes, "a.rs", "a.rs: 6 tests ran as 2 runs.".into());
        assert_eq!(notes.contains("a.rs: 6 tests ran as 2 runs."), inserted, "{label}");
        if let Some(first) = prior { assert!(notes.contains(first), "{label}"); }
    }
}

#[test]
fn fixed_size_counts_environment_only_for_shared_limits() {
    let runner = &[("A".into(), "1".into())][..];
    let inherited = &[("HOME".into(), "/tmp".into())][..];
    let headroom = if cfg!(target_os = "macos") { 10758 } else { 41478 };
    for (name, env, parent, counts_env, expected) in [
        ("program only", &[][..], &[][..], true, 39 + headroom),
        ("runner environment", runner, &[][..], true, 51 + headroom),
        ("both environments", runner, inherited, true, 69 + headroom),
        ("command line only", runner, inherited, false, 39),
    ] {
        assert_eq!(fixed_size(OsStr::new("cargo"), env, parent, counts_env), expected, "{name}");
    }
}
