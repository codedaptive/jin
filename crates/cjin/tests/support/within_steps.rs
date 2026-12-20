use super::scratch_ting::ScratchTing;
use std::path::Path;
use std::process::Output;

pub(crate) fn write(top: &Path, file: &str, text: &str) {
    let path = top.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

pub(crate) fn prove(top: &Path, ting: &ScratchTing, args: &[&str]) -> (Output, serde_json::Value) {
    let out = ting.cjin().current_dir(top)
        .args(["prove", "--level", "zut", "--json"]).args(args).output().unwrap();
    let value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    (out, value)
}
