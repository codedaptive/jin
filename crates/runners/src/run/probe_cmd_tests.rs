use std::ffi::OsStr;
use std::path::PathBuf;
use std::time::Duration;

use procio::Cmd;

use super::probe_cmd::probe_cmd;

#[test]
fn probe_cmd_preserves_folder_and_environment_and_disables_corepack_network() {
    let base = Cmd {
        cwd: Some(PathBuf::from("/repo")),
        env: vec![("COREPACK_ENABLE_NETWORK".into(), "1".into())],
        env_remove: vec!["OTHER".into()],
        timeout: Some(Duration::from_secs(2)),
        ..Cmd::new("base")
    };
    let actual = probe_cmd(&base, OsStr::new("tool"), &["--version".into(), "extra".into()]);
    let expected = Cmd {
        args: vec!["--version".into(), "extra".into()],
        cwd: Some(PathBuf::from("/repo")),
        env: vec![("COREPACK_ENABLE_NETWORK".into(), "1".into()), ("COREPACK_ENABLE_NETWORK".into(), "0".into())],
        timeout: Some(Duration::from_secs(10)),
        ..Cmd::new("tool")
    };
    assert_eq!(actual, expected);
}
