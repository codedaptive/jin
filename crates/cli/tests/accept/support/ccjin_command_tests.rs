use std::ffi::OsStr;

use super::ccjin_command::ccjin_command;
use super::World;

#[test]
fn the_command_is_the_built_ccjin_in_the_dir_with_the_args_the_worlds_home_and_no_session() {
    let w = World::new();
    let cmd = ccjin_command(&w, &w.root, &["run", "--json", "demo"]);
    assert_eq!(cmd.get_program(), OsStr::new(env!("CARGO_BIN_EXE_ccjin")));
    assert_eq!(cmd.get_current_dir(), Some(w.root.as_path()));
    assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["run", "--json", "demo"]);
    let envs: Vec<(&OsStr, Option<&OsStr>)> = cmd.get_envs().collect();
    assert!(envs.contains(&(OsStr::new("HOME"), Some(w.home.as_os_str()))), "{envs:?}");
    let session = envs.iter().find(|(k, _)| k.to_string_lossy().starts_with("CODETEAM_"));
    assert!(session.is_none(), "{session:?}");
}
