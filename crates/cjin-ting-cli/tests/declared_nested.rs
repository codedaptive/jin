// codechi:test zit
use cjin_ting::Declaration;
#[cfg(unix)]
use cjin_ting::Ting;
#[cfg(unix)]
use cjin_ting_cli::CliTing;
#[cfg(unix)]
use std::{env, fs, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::Command};

#[cfg(unix)]
struct ScratchDaemon(PathBuf);

#[cfg(unix)]
impl Drop for ScratchDaemon {
    fn drop(&mut self) {
        let _ = Command::new(&self.0).args(["daemon", "--stop"]).output();
    }
}

#[cfg(unix)]
fn quoted(value: &std::ffi::OsStr) -> String {
    format!("'{}'", value.to_str().unwrap().replace('\'', "'\\''"))
}

#[cfg(unix)]
fn git(repo: &Path, args: &[&str]) {
    let output = Command::new("git").current_dir(repo).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

#[cfg(unix)]
fn toolchain_env() -> Vec<(&'static str, PathBuf)> {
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

#[cfg(unix)]
fn private_ccting(temp: &Path, home: &Path, state: &Path, repo: &Path) -> (PathBuf, Command) {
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
    (wrapper, init)
}

fn check_declared(found: Option<&[Declaration]>, name: &str, path: &str) -> Option<String> {
    if let Some([declaration]) = found {
        let mut segments = declaration.qualified.rsplit("::");
        if declaration.path == path && segments.next() == Some(name)
            && segments.all(|owner| owner.starts_with(char::is_lowercase))
        {
            eprintln!("PASS {name}: {found:?}");
            return None;
        }
    }
    Some(format!("FAIL {name}: expected one declaration at {path} whose owners all start lowercase; actual {found:?}"))
}

#[test]
fn check_declared_needs_every_owner_lowercase() {
    let path = "crates/k/src/x_tests.rs";
    let mut failures = Vec::new();
    for (qualified, expected) in [
        ("integration::x_nested_unique_name", None),
        ("inner::integration::x_nested_unique_name", None),
        ("Outer::inner::x_nested_unique_name", Some(())),
        ("inner::Outer::x_nested_unique_name", Some(())),
        ("x_nested_unique_name", None),
    ] {
        let found = [Declaration { path: path.into(), qualified: qualified.into() }];
        let actual = check_declared(Some(&found), "x_nested_unique_name", path);
        if actual.as_ref().map(|_| ()) == expected {
            eprintln!("PASS {qualified}");
        } else {
            failures.push(format!("FAIL {qualified}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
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

    let (wrapper, mut init) = private_ccting(temp.path(), &home, &state, &repo);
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
        std::time::Instant::now() + std::time::Duration::from_secs(3600),
    );
    let raw = Command::new(&wrapper)
        .args(["grep", "--json", r"\bfn\s+(x_nested_unique_name|y_nested_unique_name)\b", "--in", "crates/k", "-p"])
        .arg(&repo).output().unwrap();
    let raw = format!("status: {}\nstdout: {}\nstderr: {}", raw.status, String::from_utf8_lossy(&raw.stdout), String::from_utf8_lossy(&raw.stderr));
    let answer = answer.unwrap_or_else(|error| panic!("declared_all failed: {error}; raw Ting JSON: {raw}"));
    let failures: Vec<_> = [
        ("x_nested_unique_name", "crates/k/src/x_tests.rs"),
        ("y_nested_unique_name", "crates/k/src/y_tests.rs"),
    ].into_iter().filter_map(|(name, path)| check_declared(answer.get(name).map(Vec::as_slice), name, path)).collect();
    assert!(failures.is_empty(), "{}\nraw answer: {answer:?}\nraw Ting JSON: {raw}", failures.join("\n"));
}
