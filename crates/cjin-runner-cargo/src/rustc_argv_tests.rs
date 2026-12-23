use super::rustc_argv::rustc_argv;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn only_external_sources_use_the_callers_wrapper() {
    for (case, top, caller, flags, expected) in [
        ("member", "/repo", "cache", "--crate-name member member/lib.rs", "rustc --crate-name member member/lib.rs"),
        ("second member", "/repo", "cache", "other/src/main.rs", "rustc other/src/main.rs"),
        ("nonmember", "/repo", "cache", "../local/src/lib.rs", "rustc ../local/src/lib.rs"),
        ("outside path", "/repo", "cache", "../../repo-ext/lib.rs", "cache rustc ../../repo-ext/lib.rs"),
        ("registry", "/repo", "cache", "/home/.cargo/registry/src/lib.rs", "cache rustc /home/.cargo/registry/src/lib.rs"),
        ("git", "/repo", "cache", "/home/.cargo/git/checkouts/pkg/lib.rs", "cache rustc /home/.cargo/git/checkouts/pkg/lib.rs"),
        ("unset", "/repo", "", "/external/lib.rs", "rustc /external/lib.rs"),
        ("version", "/repo", "cache", "-vV", "rustc -vV"),
        ("probe", "/repo", "cache", "- --print=cfg", "rustc - --print=cfg"),
        ("option value", "/repo", "cache", "-o /tmp/out.rs member/lib.rs", "rustc -o /tmp/out.rs member/lib.rs"),
        ("linked top", "/alias", "cache", "/repo/member/lib.rs", "rustc /repo/member/lib.rs"),
        ("linked source", "/repo", "cache", "/outside/link.rs", "rustc /outside/link.rs"),
    ] {
        let args = ["ccjin", "rustc"].into_iter().chain(flags.split_whitespace()).map(OsString::from).collect();
        let routed = rustc_argv(args, Path::new("/repo/workspace"), Path::new(top), caller.into(), |p| {
            match p.to_str()? {
                "/alias" => Some(PathBuf::from("/repo")),
                "/outside/link.rs" => Some(PathBuf::from("/repo/member/lib.rs")),
                _ => None,
            }
        });
        assert_eq!(routed, expected.split_whitespace().collect::<Vec<_>>(), "{case}");
    }
}
