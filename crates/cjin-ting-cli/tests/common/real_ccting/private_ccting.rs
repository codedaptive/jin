#![cfg(unix)]
use std::{env, fs, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::Command};

use super::{quoted::quoted, scratch_init::ScratchInit, toolchain_env::toolchain_env};

pub fn private_ccting(temp: &Path, home: &Path, state: &Path, repo: &Path) -> (PathBuf, ScratchInit) {
    let program = env::var_os("CJIN_CCTING").unwrap_or_else(|| "ccting".into());
    let wrapper = temp.join("private-ccting");
    let mut script = format!("#!/bin/sh\nexport HOME={}\nexport CCTING_STATE_DIR={}\n", quoted(home.as_os_str()), quoted(state.as_os_str()));
    let mut init = Command::new(&program);
    init.arg("init").arg(repo).env("HOME", home).env("CCTING_STATE_DIR", state);
    for (name, value) in toolchain_env() {
        script.push_str(&format!("export {name}={}\n", quoted(value.as_os_str())));
        init.env(name, value);
    }
    script.push_str(&format!("exec {} \"$@\"\n", quoted(&program)));
    fs::write(&wrapper, script).unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
    (wrapper, ScratchInit { command: init, stderr: temp.join("ccting-init.stderr") })
}
