use super::tool_copies::tool_copies;

#[test]
fn tool_copies_returns_the_tools_folder_without_homebrew_links() {
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::symlink;
        use std::path::Path;

        let mut failures = Vec::new();
        for (case, seeded) in [("fresh", false), ("stale links", true)] {
            let state = tempfile::tempdir().unwrap();
            let tools = state.path().join("tools");
            std::fs::create_dir(&tools).unwrap();
            let keep_target = tools.join(".hardened/abc/keep");
            symlink(&keep_target, tools.join("keep")).unwrap();
            std::fs::write(tools.join("notes"), b"notes").unwrap();
            if seeded {
                for (name, target) in [
                    ("sh", "/opt/homebrew/bin/bash"),
                    ("clang", "/opt/homebrew/opt/llvm/bin/clang"),
                    ("cat", "/opt/homebrew/opt/coreutils/libexec/gnubin/cat"),
                ] {
                    symlink(target, tools.join(name)).unwrap();
                }
            }
            assert_eq!(tool_copies(state.path()), Some(plain_path::canonical(&tools, |_| false).unwrap()), "{case}: return path");
            assert_eq!(std::fs::read_link(tools.join("keep")).unwrap(), keep_target, "{case}: keep");
            assert_eq!(std::fs::read(tools.join("notes")).unwrap(), b"notes", "{case}: notes");
            let offenders: Vec<_> = std::fs::read_dir(&tools).unwrap().map(|entry| entry.unwrap().path())
                .filter_map(|path| {
                    let target = std::fs::read_link(&path).ok()?;
                    target.starts_with(Path::new("/opt/homebrew")).then_some((path, target))
                }).collect();
            if !offenders.is_empty() {
                failures.push((case, offenders));
            }
        }
        assert!(failures.is_empty(), "Homebrew links by case: {failures:?}");
    }
    #[cfg(not(target_os = "macos"))]
    {
        let state = tempfile::tempdir().unwrap();
        assert_eq!(tool_copies(state.path()), None, "non-macOS: return path");
    }
}
