use super::scratch_ting::ScratchTing;
use std::path::Path;
use std::process::{Command, Output};

pub(crate) fn init_command(top: &Path, ting: &ScratchTing) -> Command {
    let mut command = ting.cjin();
    for (var, value) in [("RUSTUP_HOME", option_env!("RUSTUP_HOME")), ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"))] {
        if let Some(value) = value {
            command.env(var, value);
        }
    }
    command.current_dir(top).env("CARGO_TARGET_DIR", top.join("target")).arg("init");
    command
}

pub(crate) fn init(top: &Path, ting: &ScratchTing) -> Output {
    init_command(top, ting).output().unwrap()
}

pub(crate) fn undeclared(top: &Path, ting: &ScratchTing) -> String {
    let out = init_command(top, ting).arg("--undeclared").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}
