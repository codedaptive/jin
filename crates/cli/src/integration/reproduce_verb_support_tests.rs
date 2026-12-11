//! Fixture and helpers of the `ccjin reproduce` integration test: a measure check, run_main_env and receipt paths, and the
//! tool shim it and the `ccjin run` test ask for a version.
use std::fs;
use std::path::PathBuf;

use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

/// The measure check: `speed=100 ops` where the folder has a `local.txt`, else `speed=50 ops`.
pub(super) fn check() -> String {
    let run = shell_words(
        "if [ -f local.txt ]; then echo 'speed=100 ops'; else echo 'speed=50 ops'; fi",
        "if exist local.txt (echo speed=100 ops) else (echo speed=50 ops)",
    );
    format!("[[check]]\nid = \"speed\"\nkind = \"measure\"\nnumbers = {{ speed = {{}} }}\nrun = {run:?}\n")
}

pub(super) fn invoke(repo: &Scratch, home: &Scratch, args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let moot = crate::moot::MootEnv::default();
    let code = crate::run_main_env(
        &args,
        &crate::seam::Wired,
        &repo.0,
        Some(&home.0),
        None,
        None,
        None,
        0,
        &moot,
        &mut out,
        &mut err,
    );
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

/// Writes a `probe-tool` into `shim` and gives its path: asked its version, it answers `probe-tool 1.0.0` when run
/// in `repo`'s own folder and `probe-tool 2.0.0` anywhere else (a sealed copy, a checkout of a commit). On unix it
/// compares `pwd -P` with `repo`'s real path. On Windows it is `probe-tool.cmd` and looks for a marker this writes
/// into `repo`'s `.git` folder, which no copy or checkout has: `%CD%` would not match `canonicalize`'s `\\?\` form.
pub(super) fn probe_tool(shim: &Scratch, repo: &Scratch) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        shim.write("probe-tool", &format!(
            "#!/bin/sh\nif [ \"$(pwd -P)\" = '{}' ]; then echo 'probe-tool 1.0.0'; else echo 'probe-tool 2.0.0'; fi\n",
            repo.0.canonicalize().unwrap().display()
        ));
        let path = shim.0.join("probe-tool");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }
    #[cfg(windows)]
    {
        repo.write(".git/probe-marker", "");
        shim.write(
            "probe-tool.cmd",
            "@echo off\r\nif exist .git\\probe-marker (echo probe-tool 1.0.0) else (echo probe-tool 2.0.0)\r\n",
        );
        shim.0.join("probe-tool.cmd")
    }
}
