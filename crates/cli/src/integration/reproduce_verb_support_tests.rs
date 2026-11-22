//! Fixture and helpers of the `tn reproduce` integration test: a measure check, run_main and receipt paths.
use std::fs;
use std::path::PathBuf;

use super::scratch_repo::Scratch;

pub(super) const CHECK: &str = r#"[[check]]
id = "speed"
kind = "measure"
numbers = { speed = {} }
run = ["sh", "-c", "if [ -f local.txt ]; then echo 'speed=100 ops'; else echo 'speed=50 ops'; fi"]
"#;

pub(super) fn invoke(repo: &Scratch, home: &Scratch, args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = crate::run_main(&args, &crate::seam::Wired, &repo.0, Some(&home.0), 0, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

pub(super) fn receipt_paths(repo: &Scratch, dir: &str) -> Vec<PathBuf> {
    let path = repo.0.join(dir);
    if !path.exists() {
        return Vec::new();
    }
    fs::read_dir(path).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect()
}
