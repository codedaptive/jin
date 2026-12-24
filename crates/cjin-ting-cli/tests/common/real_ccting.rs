#![cfg(unix)]
use std::{env, fs, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::{Command, ExitStatus, Stdio}};

pub struct ScratchDaemon(pub PathBuf);

impl Drop for ScratchDaemon {
    fn drop(&mut self) {
        let _ = Command::new(&self.0)
            .args(["daemon", "--stop"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

pub struct ScratchInit {
    command: Command,
    stderr: PathBuf,
}

impl ScratchInit {
    pub fn run(mut self) -> std::io::Result<(ExitStatus, String)> {
        let file = fs::File::create(&self.stderr)?;
        let status = self.command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::from(file)).status()?;
        Ok((status, String::from_utf8_lossy(&fs::read(&self.stderr)?).into_owned()))
    }
}

pub fn quoted(value: &std::ffi::OsStr) -> String {
    format!("'{}'", value.to_str().unwrap().replace('\'', "'\\''"))
}

pub fn git(repo: &Path, args: &[&str]) {
    let output = Command::new("git").current_dir(repo).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

pub fn toolchain_env() -> Vec<(&'static str, PathBuf)> {
    let original_home = env::var_os("HOME").map(PathBuf::from);
    let mut values = Vec::new();
    for (name, built, under_home) in [
        ("RUSTUP_HOME", option_env!("RUSTUP_HOME"), Some(".rustup")),
        ("CARGO_HOME", option_env!("CARGO_HOME"), Some(".cargo")),
        ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"), None),
    ] {
        if env::var_os(name).is_some() {
            continue;
        }
        if let Some(value) = built.map(PathBuf::from).or_else(|| Some(original_home.as_ref()?.join(under_home?))) {
            values.push((name, value));
        }
    }
    values
}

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
