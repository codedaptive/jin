#![cfg(unix)]

use super::package_cover::workspace;
use checks::Cover;
use receipts::Verdict;
use runners::cover::{covered_code_and_package_in, read_folder};
use runners::measure::run_measure_and_versions_from;
use runners::{CheckRun, RunOptions, Watch};
use std::process::Command;
use std::time::Duration;

fn run_package(command: &str) -> CheckRun {
    let (dir, mut check) = workspace();
    for args in [
        vec!["add", "."],
        vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"],
    ] {
        assert!(Command::new("git").args(args).current_dir(dir.path("")).status().unwrap().success());
    }
    check.cover = Cover::Package(Some("app".into()));
    check.run = ["sh", "-c", command].into_iter().map(str::to_owned).collect();
    dir.run(&check)
}

macro_rules! package_cover_changed_cases {
    ($( $name:ident: $command:literal => $reason:literal ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let result = run_package($command);
                assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
                assert_eq!(result.outcome.reason, $reason);
                assert!(result.code_before.is_some());
                assert!(result.code_after.is_some());
                assert_ne!(result.code_before, result.code_after);
            }
        )+
    };
}

package_cover_changed_cases! {
    package_cover_keeps_before_run_paths_when_manifest_changes: "printf '[package]\nname = \"renamed\"\nversion = \"0.1.0\"\nedition = \"2021\"\n' > Cargo.toml"
        => "covered code changed during the run: crates/app/Cargo.toml",
    package_cover_detects_new_file_in_package_folder: "printf x > src/new.rs"
        => "covered code changed during the run: crates/app/src/new.rs",
}

#[test]
fn run_measure_and_versions_from_rereads_passed_package_paths() {
    for (label, path, verdict, changed, reason) in [
        (
            "passed package",
            "crates/other/src/lib.rs",
            Verdict::Broken,
            true,
            "covered code changed during the run: crates/other/src/lib.rs",
        ),
        ("manifest package", "crates/app/src/lib.rs", Verdict::Proven, false, ""),
    ] {
        let (dir, mut check) = workspace();
        for args in [
            vec!["add", "."],
            vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"],
        ] {
            assert!(Command::new("git").args(args).current_dir(dir.path("")).status().unwrap().success(), "{label}");
        }
        check.cover = Cover::Package(Some("app".into()));
        check.run = vec!["sh".into(), "-c".into(), format!("printf changed > ../../{path}")];
        let folder = read_folder(&dir.path("")).unwrap();
        let options = RunOptions {
            before: Some(covered_code_and_package_in(&folder, &check).unwrap().0),
            ..RunOptions::default()
        };
        let mut other = check.clone();
        other.cover = Cover::Package(Some("other".into()));
        let before = covered_code_and_package_in(&folder, &other).unwrap();
        assert_eq!(before.1, ["Cargo.toml", "crates/other"], "{label}");
        assert_ne!(options.before.as_ref().unwrap().hash, before.0.hash, "{label}");
        let hash = before.0.hash.clone();
        let watch = Watch {
            tick: Duration::from_millis(100),
            kill_grace: Duration::from_secs(1),
            alive_every: None,
            pass_through: false,
        };
        let result = run_measure_and_versions_from(
            &check, &[], &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"), &watch, &options, before,
        ).0.run;
        assert_eq!(result.outcome.verdict, verdict, "{label}: {}", result.outcome.reason);
        if changed {
            assert_eq!(result.outcome.reason, reason, "{label}");
        }
        assert_eq!(result.code_before.as_deref(), Some(hash.as_str()), "{label}");
        assert!(result.code_after.is_some(), "{label}");
        assert_eq!(result.code_before != result.code_after, changed, "{label}");
    }
}

#[test]
fn package_cover_ignores_new_top_level_file() {
    let result = run_package("printf 'created by run\n' > ../../made_by_run.txt");
    assert!(result.code_before.is_some());
    assert!(result.code_after.is_some());
    assert_eq!(result.code_before, result.code_after);
    assert!(!result.outcome.reason.starts_with("covered code changed during the run"), "{}", result.outcome.reason);
}
