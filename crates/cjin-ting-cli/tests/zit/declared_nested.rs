// codechi:test zit
use cjin_ting::Declaration;
#[cfg(unix)]
use cjin_ting::Ting;
#[cfg(unix)]
use cjin_ting_cli::CliTing;
#[cfg(unix)]
use std::{fs, process::Command};
#[cfg(unix)]
#[path = "../common/real_ccting/mod.rs"]
#[allow(dead_code)]
mod real_ccting;
#[cfg(unix)]
use real_ccting::{git, private_ccting, ScratchDaemon};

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

    let (wrapper, init) = private_ccting(temp.path(), &home, &state, &repo);
    let _daemon = ScratchDaemon(wrapper.clone());
    let (status, stderr) = init.run().unwrap_or_else(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            panic!("ccting is not installed (PATH or CJIN_CCTING)");
        }
        panic!("ccting could not index a scratch repository: {error}");
    });
    assert!(status.success(), "ccting could not index a scratch repository: {stderr}");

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
    ].into_iter().filter_map(|(name, path)| check_declared(answer.get(name).and_then(|value| value.as_ref().ok()).map(Vec::as_slice), name, path)).collect();
    assert!(failures.is_empty(), "{}\nraw answer: {answer:?}\nraw Ting JSON: {raw}", failures.join("\n"));
}
