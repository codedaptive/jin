// codechi:test zut
use super::built_folders::built_folders;
use std::path::{Path, PathBuf};

#[test]
fn built_folders_keep_the_repository_state_and_effective_target_in_order() {
    for (label, top, command, own, expected) in [
        ("plain", "/repo", None, None, Ok(if cfg!(windows) { "/repo;/state" } else { "/repo:/state" })),
        ("command", "/repo", Some("/out"), Some("/own"), Ok(if cfg!(windows) { "/repo;/state;/out" } else { "/repo:/state:/out" })),
        ("inherited", "/repo", None, Some("/own"), Ok(if cfg!(windows) { "/repo;/state;/own" } else { "/repo:/state:/own" })),
        ("relative", "/repo", Some("target"), None, Ok(if cfg!(windows) { "/repo;/state;/repo\\target" } else { "/repo:/state:/repo/target" })),
        #[cfg(unix)]
        ("unjoinable", "/re:po", None, None, Err(PathBuf::from("/re:po"))),
        #[cfg(windows)]
        ("unjoinable", "/re;\"po", None, None, Err(PathBuf::from("/re;\"po"))),
    ] {
        let env: Vec<_> = command.into_iter().map(|dir| ("CARGO_TARGET_DIR".into(), dir.into())).collect();
        let folders = built_folders(Path::new(top), Path::new("/state"), &env, &|key| {
            assert_eq!(key, "CARGO_TARGET_DIR");
            own.map(Into::into)
        });
        assert_eq!(folders, expected.map(str::to_owned), "{label}");
    }
}
