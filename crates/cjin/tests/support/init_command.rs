use crate::scratch_ting::ScratchTing;
use std::path::Path;
use std::process::Command;

pub(super) fn init_command(top: &Path, ting: &ScratchTing) -> Command {
    let mut command = ting.cjin();
    for (var, value) in [("RUSTUP_HOME", option_env!("RUSTUP_HOME")), ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"))] {
        if let Some(value) = value {
            command.env(var, value);
        }
    }
    command.current_dir(top).env("CARGO_TARGET_DIR", top.join("target")).arg("init");
    command
}
