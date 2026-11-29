use super::support::TempDir;
use checks::Check;
use std::process::Command;

pub fn expected_version(dir: &TempDir, check: &Check, tool: &str) -> String {
    let output = Command::new(tool).arg("--version").current_dir(dir.path(""))
        .envs(&check.env).output().unwrap();
    assert!(output.status.success(), "{tool} --version: {}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    let prefix = if tool == "vitest" { "vitest/" } else { "pytest " };
    let line = text.lines().next().unwrap();
    line.strip_prefix(prefix).unwrap_or_else(|| panic!("unexpected {tool} version: {text}"))
        .split_whitespace().next().unwrap().to_owned()
}
