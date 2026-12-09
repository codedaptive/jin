use std::path::PathBuf;

use crate::{scrub_text, ScrubContext};

#[test]
fn scrub_text_removes_real_person_environment_values() {
    // USERPROFILE holds a home folder, an absolute path, so it is replaced by `[path]`; USER, LOGNAME and USERNAME
    // hold a person's name, so each is replaced by `[env]`.
    let cases: Vec<_> = [("USER", "[env]"), ("LOGNAME", "[env]"), ("USERNAME", "[env]"), ("USERPROFILE", "[path]")]
        .into_iter()
        .filter_map(|(name, marker)| std::env::var(name).ok().map(|value| (name, marker, value)))
        .collect();
    assert!(!cases.is_empty(), "none of USER, LOGNAME, USERNAME or USERPROFILE is set in the process environment");

    for (name, marker, value) in cases {
        if !value.chars().any(char::is_alphanumeric) {
            continue;
        }
        let ctx = ScrubContext {
            repo_root: PathBuf::from("/work/repo"),
            host_name: "buildbox-7".into(),
            env_values: vec![value.clone()],
        };
        assert_eq!(scrub_text(&format!("ran by {value} today"), &ctx), format!("ran by {marker} today"), "{name}");
    }
}
