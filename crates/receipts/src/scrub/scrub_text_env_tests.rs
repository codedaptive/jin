use std::path::PathBuf;

use crate::{scrub_text, ScrubContext};

#[test]
fn scrub_text_removes_real_person_environment_values() {
    let cases: Vec<_> = ["USER", "LOGNAME"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok().map(|value| (name, value)))
        .collect();
    assert!(!cases.is_empty(), "neither USER nor LOGNAME is set in the process environment");

    for (name, value) in cases {
        if !value.chars().any(char::is_alphanumeric) {
            continue;
        }
        let ctx = ScrubContext {
            repo_root: PathBuf::from("/work/repo"),
            host_name: "buildbox-7".into(),
            env_values: vec![value.clone()],
        };
        let expected = if value.starts_with('/') { "ran by [path] today" } else { "ran by [env] today" };
        assert_eq!(scrub_text(&format!("ran by {value} today"), &ctx), expected, "{name}");
    }
}
