// codechi:test zit
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_cargo::{package_roots, Cargo};
use cjin_tracer_procio::Procio;
use std::{collections::BTreeSet, fs};

#[test]
fn package_roots_workspace_members() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    fs::create_dir_all(top.join("src")).unwrap();
    fs::write(
        top.join("Cargo.toml"),
        "[package]\nname = 'rootpkg'\nversion = '0.1.0'\nedition = '2021'\n\
         [dependencies]\nalpha = { path = 'crates/alpha' }\n\
         [workspace]\nmembers = ['crates/*']\n",
    ).unwrap();
    fs::write(top.join("src/lib.rs"), "").unwrap();
    for name in ["alpha", "beta"] {
        let package = top.join("crates").join(name);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2021'\n"),
        ).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
    }

    let rows: &[(&str, &[&str], &[&str])] = &[
        ("workspace root", &["."], &["", "crates/alpha", "crates/beta"]),
        ("overlapping roots", &[".", "crates"], &["", "crates/alpha", "crates/beta"]),
    ];
    let mut failed = Vec::new();
    for (name, roots, expected) in rows {
        let roots: Vec<String> = roots.iter().map(|root| (*root).to_string()).collect();
        let actual = package_roots(top, &roots, None);
        let expected: Vec<String> = expected.iter().map(|root| (*root).to_string()).collect();
        if actual != Ok(expected.clone()) {
            failed.push(*name);
            eprintln!("FAIL {name}: expected {expected:?}, got {actual:?}");
        } else {
            eprintln!("PASS {name}");
        }
    }
    assert_eq!(failed, Vec::<&str>::new());
}

#[test]
fn package_roots_nested_members() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    fs::write(
        top.join("Cargo.toml"),
        "[workspace]\nmembers = ['crates/alpha', 'crates/alpha/sub']\n",
    ).unwrap();
    for (path, name) in [("crates/alpha", "alpha"), ("crates/alpha/sub", "sub"), ("crates/alpha/stray", "stray")] {
        let package = top.join(path);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2021'\n"),
        ).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
    }

    let rows: &[(&str, &[&str], &[&str])] = &[
        ("nested member", &["crates/alpha"], &["crates/alpha", "crates/alpha/sub"]),
        ("nested member also root", &["crates/alpha", "crates/alpha/sub"], &["crates/alpha", "crates/alpha/sub"]),
    ];
    let mut failed = Vec::new();
    for (name, roots, expected) in rows {
        let roots: Vec<String> = roots.iter().map(|root| (*root).to_string()).collect();
        let actual = package_roots(top, &roots, None);
        let expected: Vec<String> = expected.iter().map(|root| (*root).to_string()).collect();
        if actual != Ok(expected.clone()) {
            failed.push(*name);
            eprintln!("FAIL {name}: expected {expected:?}, got {actual:?}");
        } else {
            eprintln!("PASS {name}");
        }
    }
    assert_eq!(failed, Vec::<&str>::new());
}

#[test]
fn workspace_members_listing() {
    let rows: &[(&str, &[&str])] = &[
        ("workspace root", &["."]),
        ("overlapping roots", &[".", "crates"]),
    ];
    let expected = [
        "r:/unit/rootpkg::tests::root_test",
        "r:crates/alpha/unit/alpha::tests::alpha_test",
        "r:crates/beta/unit/beta::tests::beta_test",
    ];
    let mut failed = Vec::new();
    for (name, roots) in rows {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path().canonicalize().unwrap();
        fs::create_dir_all(top.join(".cargo")).unwrap();
        fs::write(top.join(".cargo/config.toml"), "[net]\noffline = true\n").unwrap();
        fs::create_dir_all(top.join("src")).unwrap();
        fs::write(top.join("Cargo.toml"), "[package]\nname='rootpkg'\nversion='0.1.0'\nedition='2021'\n[workspace]\nmembers=['crates/*']\n").unwrap();
        fs::write(top.join("src/lib.rs"), "#[cfg(test)] mod tests { #[test] fn root_test() {} }\n").unwrap();
        for package in ["alpha", "beta"] {
            let path = top.join("crates").join(package);
            fs::create_dir_all(path.join("src")).unwrap();
            fs::write(path.join("Cargo.toml"), format!("[package]\nname='{package}'\nversion='0.1.0'\nedition='2021'\n")).unwrap();
            fs::write(path.join("src/lib.rs"), format!("#[cfg(test)] mod tests {{ #[test] fn {package}_test() {{}} }}\n")).unwrap();
        }
        let roots: Vec<String> = roots.iter().map(|root| (*root).to_string()).collect();
        let config = JinConfig {
            runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: roots.iter().map(|root| root.as_str().into()).collect(), program: None }],
            ..Default::default()
        };
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone());
        let tracked = BTreeSet::new();
        let cargo = Cargo::new(Execution {
            config: &config, tracked: &tracked, evaluator: &evaluator, state: &state,
            tracer: &Procio, events: None,
        }).listing_only();
        let mut actual = Vec::new();
        for root in package_roots(&top, &roots, None).unwrap() {
            actual.extend(cargo.list(&cjin_runner::ListingCall {
                runner: &config.runners[0],
                root: &root,
                end: std::time::Instant::now() + std::time::Duration::from_secs(3600),
            }).unwrap().tests);
        }
        actual.sort();
        if actual != expected {
            failed.push(*name);
            eprintln!("FAIL {name}: expected {expected:?}, got {actual:?}");
        } else {
            eprintln!("PASS {name}");
        }
    }
    assert_eq!(failed, Vec::<&str>::new());
}
