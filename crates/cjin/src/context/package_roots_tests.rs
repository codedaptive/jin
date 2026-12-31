// codechi:test zut
use super::package_roots;
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
use cjin_runner::RunFault;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) struct Sparse(pub Result<BTreeSet<String>, String>);

impl Repository for Sparse {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> { Ok(None) }

    fn files(&self, _: &Path) -> Result<Files, RunFault> {
        Ok(Files {
            tracked: BTreeSet::from(["here/Cargo.toml".into(), "zone/left/Cargo.toml".into(), "other/Cargo.toml".into()]),
            ..Files::default()
        })
    }

    fn left_out_files(&self, _: &Path) -> Result<BTreeSet<String>, RunFault> { self.0.clone().map_err(RunFault::Failed) }
    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
}

#[test]
fn package_roots_preserves_unexpanded_roots_and_reports_git_errors() {
    for (kind, roots, left_out, expected) in [
        ("cargo", ["zone/left", "other"], Ok(BTreeSet::from(["zone/left/Cargo.toml".into(), "other/Cargo.toml".into()])),
            Ok(["zone/left", "other"])),
        ("pytest", ["zone/left", "here"], Ok(BTreeSet::from(["zone/left/Cargo.toml".into()])), Ok(["zone/left", "here"])),
        ("cargo", ["zone/left", "here"], Err("git failed".into()),
            Err("tool fault: git; slower path: the same command once git answers")),
    ] {
        let config = JinConfig {
            runners: vec![RunnerConfig {
                name: "tests".into(), kind: kind.into(), roots: roots.into_iter().map(Into::into).collect(), program: None,
            }],
            ..JinConfig::default()
        };
        let result = package_roots(&Sparse(left_out), Path::new("/work"), config);
        match expected {
            Ok(paths) => {
                let (config, failed) = result.unwrap();
                assert_eq!(config.runners[0].roots, paths.map(cjin_cases::TestRoot::from), "{kind}");
                assert!(failed.is_empty(), "{kind}: {failed:?}");
            },
            Err(line) => assert_eq!(result.unwrap_err().message().lines().last(), Some(line)),
        }
    }
}
