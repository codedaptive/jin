// codechi:test zut
use super::left_out_member;
use cjin_cases::ToolFault;
use std::path::Path;

fn left_out_member_row(text: &str, exists: bool, expected: bool) {
    let seen = std::time::Instant::now();
    let result = left_out_member(text, Path::new("/w/top"), |path| {
        assert_eq!(path, Path::new("/w/top/w/b/Cargo.toml"));
        exists
    }, seen);
    if expected {
        let met = result.unwrap();
        assert_eq!(met.met, seen);
        let fault = met.fault;
        let error = fault.error(&met.cause);
        assert_eq!(fault.reason, "left-out");
        assert_eq!(fault.slower_path, "prove in a folder that holds it: w/b/Cargo.toml");
        let lines: Vec<_> = error.lines().collect();
        assert_eq!(lines.len(), 2, "{error}");
        assert_eq!(error.matches("w/b/Cargo.toml").count(), 1, "{error}");
        assert_eq!(lines[1].matches("w/b/Cargo.toml").count(), 1, "{error}");
    } else {
        assert_eq!(result, None);
    }
}

macro_rules! rows {
    ($($name:ident: ($text:expr, $exists:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { left_out_member_row($text, $exists, $expected); })+
    };
}

const MISSING_MEMBER: &str = "error: failed to load manifest for workspace member `/w/top/w/b`\nreferenced by workspace at `/w/top/w/Cargo.toml`\n\nCaused by:\n  failed to read `/w/top/w/b/Cargo.toml`\n\nCaused by:\n  No such file or directory (os error 2)";

rows! {
    missing_member: (MISSING_MEMBER, false, true),
    existing_manifest: (MISSING_MEMBER, true, false),
    unrelated_error: ("error: failed to parse manifest", false, false),
}

#[cfg(unix)]
#[test]
fn canonical_member_under_symlinked_top() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().canonicalize().unwrap().join("real");
    std::fs::create_dir_all(real.join("top")).unwrap();
    std::os::unix::fs::symlink(&real, dir.path().join("link")).unwrap();
    let top = dir.path().join("link/top");
    let error = format!("error: failed to load manifest for workspace member `{}`", real.join("top/w/b").display());
    let result = left_out_member(&error, &top, |_| false, std::time::Instant::now());
    assert_eq!(result.as_ref().map(|m| m.fault.clone()), Some(ToolFault::new("left-out", "prove in a folder that holds it: w/b/Cargo.toml")), "{result:?}");
}
