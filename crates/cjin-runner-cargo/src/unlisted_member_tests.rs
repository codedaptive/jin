use super::unlisted_member;
use cjin_cases::ToolFault;

const CARGO_TEXT: &str = "error: current package believes it's in a workspace when it's not:\ncurrent:   /top/w/a/Cargo.toml\nworkspace: /top/w/Cargo.toml\n\nthis may be fixable by adding `w/a` to the `workspace.members` array of the manifest located at: /top/w/Cargo.toml\nAlternatively, to keep it out of the workspace, add the package to the `workspace.exclude` array, or add an empty `[workspace]` table to the package's manifest.";

fn unlisted_member_row(error: &str, matched: bool) {
    let result = unlisted_member(error);
    if !matched {
        assert_eq!(result, None);
        return;
    }
    let result = result.unwrap();
    assert!(result.starts_with("1:"), "{result}");
    assert!(result.ends_with(CARGO_TEXT), "{result}");
    for line in CARGO_TEXT.lines().filter(|line| !line.is_empty()) {
        assert!(result.contains(line), "{result}");
    }
    assert!(!result.contains("exited with"), "{result}");
    assert!(!result.contains("tool-failed"), "{result}");
    assert_eq!(ToolFault::from_text(&result), None, "{result}");
}

macro_rules! rows {
    ($($name:ident: ($error:expr, $matched:expr)),+ $(,)?) => {
        $(#[test] fn $name() { unlisted_member_row(&$error, $matched); })+
    };
}

rows! {
    cargo_refusal: (format!("cargo metadata --format-version 1 exited with exit status: 101:\n{CARGO_TEXT}\n\n  "), true),
    left_out_member: ("error: failed to load manifest for workspace member `/w/top/w/b`\nreferenced by workspace at `/w/top/w/Cargo.toml`", false),
    unrelated_error: ("error: failed to parse manifest", false),
}
