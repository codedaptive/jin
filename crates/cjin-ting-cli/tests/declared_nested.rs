// codechi:test zit
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

struct ScratchDaemon(PathBuf);

impl Drop for ScratchDaemon {
    fn drop(&mut self) {
        let _ = Command::new(&self.0).args(["daemon", "--stop"]).output();
    }
}

fn quoted(value: &std::ffi::OsStr) -> String {
    format!("'{}'", value.to_str().unwrap().replace('\'', "'\\''"))
}

fn git(repo: &Path, args: &[&str]) {
    let output = Command::new("git").current_dir(repo).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn declared_all_places_nested_tests_in_mounted_files() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("repo");
    let home = temp.path().join("home");
    let state = temp.path().join("ting");
    for folder in [&repo, &home, &state] {
        fs::create_dir(folder).unwrap();
    }
    git(&repo, &["init", "-b", "main"]);
    git(&repo, &["config", "user.name", "Fixture"]);
    git(&repo, &["config", "user.email", "fixture@example.invalid"]);
    fs::write(repo.join(".git/info/exclude"), ".ccting/\n").unwrap();
    fs::create_dir_all(repo.join("crates/k/src")).unwrap();
    for (path, text) in [
        ("crates/k/Cargo.toml", "[package]\nname = \"k\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("crates/k/src/lib.rs", "mod y;\n#[cfg(test)] mod x_tests;\n"),
        ("crates/k/src/x_tests.rs", "// codechi:test zit\nmod integration {\n    #[test]\n    fn x_nested_unique_name() {}\n}\n"),
        ("crates/k/src/y.rs", "pub fn y() {}\n#[cfg(test)]\n#[path = \"y_tests.rs\"]\nmod tests;\n"),
        ("crates/k/src/y_tests.rs", "// codechi:test zit\nmod integration {\n    #[test]\n    fn y_nested_unique_name() {}\n}\n"),
    ] {
        fs::write(repo.join(path), text).unwrap();
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-m", "fixture"]);

    let program = env::var_os("CJIN_CCTING").unwrap_or_else(|| "ccting".into());
    let wrapper = temp.path().join("private-ccting");
    let mut script = format!("#!/bin/sh\nexport HOME={}\nexport CCTING_STATE_DIR={}\n", quoted(home.as_os_str()), quoted(state.as_os_str()));
    let original_home = env::var_os("HOME").map(PathBuf::from);
    let mut init = Command::new(&program);
    init.arg("init").arg(&repo).env("HOME", &home).env("CCTING_STATE_DIR", &state);
    for (name, built, under_home) in [
        ("RUSTUP_HOME", option_env!("RUSTUP_HOME"), Some(".rustup")),
        ("CARGO_HOME", option_env!("CARGO_HOME"), Some(".cargo")),
        ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"), None),
    ] {
        if env::var_os(name).is_none() {
            if let Some(value) = built.map(PathBuf::from).or_else(|| Some(original_home.as_ref()?.join(under_home?))) {
                script.push_str(&format!("export {name}={}\n", quoted(value.as_os_str())));
                init.env(name, value);
            }
        }
    }
    script.push_str(&format!("exec {} \"$@\"\n", quoted(&program)));
    fs::write(&wrapper, script).unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
    let _daemon = ScratchDaemon(wrapper.clone());
    let output = init.output().unwrap_or_else(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            panic!("ccting is not installed (PATH or CJIN_CCTING)");
        }
        panic!("ccting could not index a scratch repository: {error}");
    });
    assert!(output.status.success(), "ccting could not index a scratch repository: {}", String::from_utf8_lossy(&output.stderr));

    let answer = CliTing::new(&wrapper, &repo).declared_all(
        &["x_nested_unique_name".into(), "y_nested_unique_name".into()],
        "crates/k",
    );
    let raw = Command::new(&wrapper)
        .args(["grep", "--json", r"\bfn\s+(x_nested_unique_name|y_nested_unique_name)\b", "--in", "crates/k", "-p"])
        .arg(&repo).output().unwrap();
    let raw = format!("status: {}\nstdout: {}\nstderr: {}", raw.status, String::from_utf8_lossy(&raw.stdout), String::from_utf8_lossy(&raw.stderr));
    let answer = answer.unwrap_or_else(|error| panic!("declared_all failed: {error}; raw Ting JSON: {raw}"));
    let mut failures = Vec::new();
    for (name, path) in [
        ("x_nested_unique_name", "crates/k/src/x_tests.rs"),
        ("y_nested_unique_name", "crates/k/src/y_tests.rs"),
    ] {
        let found = answer.get(name);
        let valid = found.is_some_and(|declarations| declarations.len() == 1 && {
            let declaration = &declarations[0];
            let mut segments: Vec<_> = declaration.qualified.split("::").collect();
            declaration.path == path && segments.pop() == Some(name)
                && segments.iter().all(|segment| segment.chars().next().is_some_and(char::is_lowercase))
        });
        if valid {
            eprintln!("PASS {name}: {found:?}");
        } else {
            failures.push(format!("FAIL {name}: expected one declaration at {path} with lowercase owners; actual {found:?}"));
        }
    }
    assert!(failures.is_empty(), "{}\nraw answer: {answer:?}\nraw Ting JSON: {raw}", failures.join("\n"));
}
