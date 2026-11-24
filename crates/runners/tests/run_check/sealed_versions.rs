use super::support::{check, TempDir};
use checks::Kind;
use runners::{RunOptions, Watch};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

#[test]
fn run_check_and_versions_probes_the_run_folder() {
    for (label, sealed) in [("sealed", true), ("unsealed", false)] {
        let dir = TempDir::new();
        // Only one installed toolchain is assumed; the shims' working folders prove where probes ran.
        for (tool, version) in [("cargo", "cargo 1.99.0 (shim)"), ("rustc", "rustc 1.99.0 (shim)")] {
            let shim = dir.outside(tool);
            let cwds = dir.outside("cwds").to_str().unwrap().replace('\'', "'\\''");
            fs::write(&shim, format!("#!/bin/sh\npwd -P >> '{cwds}'\nprintf '%s\\n' '{version}'\n")).unwrap();
            fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::write(dir.path("README"), "tracked\n").unwrap();
        fs::write(dir.path(".gitignore"), "rust-toolchain.toml\n").unwrap();
        fs::write(dir.path("rust-toolchain.toml"), "[toolchain]\nchannel = \"nightly-2000-01-01\"\n").unwrap();
        for args in [&["add", "."][..], &["commit", "-qm", "initial"][..]] {
            let output = Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
                .args(args)
                .current_dir(dir.path(""))
                .output()
                .unwrap();
            assert!(output.status.success(), "{label}: git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        }
        let cargo = dir.outside("cargo");
        let mut check = check(Kind::Test, Some("cargo"), &[cargo.to_str().unwrap(), "--version"]);
        check.env.insert("RUSTC".into(), dir.outside("rustc").to_str().unwrap().into());
        let watch = Watch {
            hang_window: Watch::default().hang_window,
            tick: Duration::from_millis(100),
            kill_grace: Duration::from_secs(1),
            alive_every: None,
            pass_through: false,
        };
        let (_, versions) = runners::run_check_and_versions(
            &check, &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
            &RunOptions { sealed, ..RunOptions::default() },
        );
        assert_eq!(versions, BTreeMap::from([
            ("cargo".to_owned(), "1.99.0".to_owned()),
            ("rustc".to_owned(), "1.99.0".to_owned()),
        ]), "{label}");
        let cwds = fs::read_to_string(dir.outside("cwds")).unwrap();
        let lines: Vec<_> = cwds.lines().collect();
        assert!(lines.len() >= 2, "{label}: expected at least two cwd records: {cwds:?}");
        let repo = fs::canonicalize(dir.path("")).unwrap();
        let scratch = fs::canonicalize(dir.outside("scratch")).unwrap();
        for cwd in lines {
            let cwd = Path::new(cwd);
            if sealed {
                assert!(cwd.starts_with(&scratch) && !cwd.starts_with(&repo), "{label}: {cwd:?}");
            } else {
                assert_eq!(cwd, repo, "{label}");
            }
        }
    }
}
