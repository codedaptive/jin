use std::path::PathBuf;

use super::is_absolute;
use crate::{scrub_text, ScrubContext};

#[test]
fn scrub_text_removes_real_person_environment_values() {
    let cases: Vec<_> = ["USER", "LOGNAME", "USERNAME", "USERPROFILE"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok().map(|value| (name, value)))
        .collect();
    assert!(!cases.is_empty(), "none of USER, LOGNAME, USERNAME or USERPROFILE is set in the process environment");

    for (name, value) in cases {
        if !value.chars().any(char::is_alphanumeric) {
            continue;
        }
        let ctx = ScrubContext {
            repo_root: PathBuf::from("/work/repo"),
            host_name: "buildbox-7".into(),
            env_values: vec![value.clone()],
        };
        // In the value pass, before the path pass, a value that is an absolute path (`is_absolute`: `/` and a
        // character that ends no path, `~/` or a drive such as `C:\`) is replaced by `[path]`, any other by `[env]`.
        let expected = if is_absolute(&value) { "ran by [path] today" } else { "ran by [env] today" };
        assert_eq!(scrub_text(&format!("ran by {value} today"), &ctx), expected, "{name}");
    }
}
