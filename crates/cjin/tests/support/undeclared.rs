use super::init_command::init_command;
use super::scratch_ting::ScratchTing;
use std::path::Path;

pub(crate) fn undeclared(top: &Path, ting: &ScratchTing) -> String {
    let out = init_command(top, ting).arg("--undeclared").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}
