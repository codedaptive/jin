use super::init_command::init_command;
use super::scratch_ting::ScratchTing;
use std::path::Path;
use std::process::Output;

pub(crate) fn init(top: &Path, ting: &ScratchTing) -> Output {
    init_command(top, ting).output().unwrap()
}
