// codechi:test zut
use super::built_folders::built_folders;
use std::path::Path;

#[test]
fn built_folders_keep_the_repository_state_and_effective_target_in_order() {
    for (label, top, command, own, unix, windows) in [
        ("plain", "/repo", None, None, Some("/repo:/state"), Some("/repo;/state")),
        ("command", "/repo", Some("/out"), Some("/own"), Some("/repo:/state:/out"), Some("/repo;/state;/out")),
        ("inherited", "/repo", None, Some("/own"), Some("/repo:/state:/own"), Some("/repo;/state;/own")),
        ("relative", "/repo", Some("target"), None, Some("/repo:/state:/repo/target"), Some("/repo;/state;/repo\\target")),
        #[cfg(unix)]
        ("unjoinable", "/re:po", None, None, None, None),
        #[cfg(windows)]
        ("unjoinable", "/re;\"po", None, None, None, None),
    ] {
        let env: Vec<_> = command.into_iter().map(|dir| ("CARGO_TARGET_DIR".into(), dir.into())).collect();
        let folders = built_folders(Path::new(top), Path::new("/state"), &env, &|key| {
            assert_eq!(key, "CARGO_TARGET_DIR");
            own.map(Into::into)
        });
        assert_eq!(folders.as_deref(), if cfg!(windows) { windows } else { unix }, "{label}");
    }
}
