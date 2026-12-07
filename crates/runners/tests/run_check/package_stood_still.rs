#![cfg(unix)]

use super::package_cover::workspace;
use checks::Cover;
use receipts::Verdict;
use std::process::Command;

macro_rules! package_cover_changed_cases {
    ($( $name:ident: $command:literal ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let (dir, mut check) = workspace();
                for args in [
                    vec!["add", "."],
                    vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"],
                ] {
                    assert!(Command::new("git").args(args).current_dir(dir.path("")).status().unwrap().success());
                }
                check.cover = Cover::Package(Some("app".into()));
                check.run = ["sh", "-c", $command].into_iter().map(str::to_owned).collect();

                let result = dir.run(&check);
                assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
                assert_eq!(result.outcome.reason, "covered code changed during the run");
                assert!(result.code_before.is_some());
                assert!(result.code_after.is_some());
                assert_ne!(result.code_before, result.code_after);
            }
        )+
    };
}

package_cover_changed_cases! {
    package_cover_keeps_before_run_paths_when_manifest_changes: "printf '[package]\nname = \"renamed\"\nversion = \"0.1.0\"\nedition = \"2021\"\n' > Cargo.toml",
    package_cover_detects_new_top_level_file: "printf 'created by run\n' > ../../made_by_run.txt",
}
