// codechi:test zut
use super::init_left_out::init_left_out;
use crate::context::package_roots_tests::Sparse;
use cjin_cases::{RunnerConfig, TestRoot};
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn init_left_out_keeps_present_roots_and_names_omissions() {
    let runners = [RunnerConfig {
        name: "rs".into(), kind: "cargo".into(), roots: vec!["here".into(), "zone/left".into()], program: None,
    }];
    for (label, left_out, expected) in [
        ("sparse", Ok(BTreeSet::from(["zone/left/Cargo.toml".into()])), Ok((
            vec!["here"], vec!["zone/left/Cargo.toml"], vec![
                "rs:zone/left was not listed: this folder leaves it out; run init in a checkout that holds it to list it",
                "zone/left/Cargo.toml is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it",
            ],
        ))),
        ("complete", Ok(BTreeSet::new()), Ok((vec!["here", "zone/left"], vec![], vec![]))),
        ("git error", Err("git failed".into()), Err("tool fault: git; slower path: the same command once git answers")),
    ] {
        let result = init_left_out(&Sparse(left_out), Path::new("/work"), &runners);
        match expected {
            Ok((roots, files, messages)) => {
                let (kept, omitted, lines) = result.unwrap();
                assert_eq!(kept.len(), 1, "{label}");
                assert_eq!(kept[0].name, "rs", "{label}");
                assert_eq!(kept[0].roots, roots.into_iter().map(TestRoot::from).collect::<Vec<_>>(), "{label}");
                assert_eq!(omitted.into_iter().collect::<Vec<_>>(), files, "{label}");
                assert_eq!(lines, messages, "{label}");
            }
            Err(line) => assert_eq!(result.unwrap_err().message().lines().last(), Some(line), "{label}"),
        }
    }
}
