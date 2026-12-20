// codechi:test zit
use cjin_runner_cargo::package_roots;
use std::fs;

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
        ("workspace root", &["."], &[".", "crates/alpha", "crates/beta"]),
        ("overlapping roots", &[".", "crates"], &[".", "crates/alpha", "crates/beta"]),
        ("plain package", &["crates/alpha"], &["crates/alpha"]),
    ];
    let mut failed = Vec::new();
    for (name, roots, expected) in rows {
        let roots: Vec<String> = roots.iter().map(|root| (*root).to_string()).collect();
        let actual = package_roots(top, &roots);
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
