use super::support::{check, cwd_shims, folder_forms, TempDir};
use checks::Kind;
use runners::{RunOptions, Watch};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[test]
fn run_check_and_versions_probes_the_run_folder() {
    for (label, sealed) in [("sealed", true), ("unsealed", false)] {
        let dir = TempDir::new();
        // Only one installed toolchain is assumed; the shims' working folders prove where probes ran.
        cwd_shims(&dir);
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
        let repo = folder_forms(&dir.path(""));
        let scratch = folder_forms(&dir.outside("scratch"));
        for cwd in lines {
            let cwd = Path::new(cwd);
            let under = |forms: &[PathBuf]| forms.iter().any(|form| cwd.starts_with(form));
            if sealed {
                assert!(under(&scratch) && !under(&repo), "{label}: {cwd:?}");
            } else {
                assert!(repo.iter().any(|form| cwd == form), "{label}: {cwd:?} is not {repo:?}");
            }
        }
    }
}
