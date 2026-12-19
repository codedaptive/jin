// codechi:test zut
use crate::{holders, stored_file::stored_file, Kept};
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use std::fs;

#[test]
fn stored_file_gives_the_id_or_the_kept_declared_file() {
    let config = JinConfig {
        runners: vec![RunnerConfig {
            name: "s".into(), kind: "swift".into(), roots: vec!["pkg".into()], program: None,
        }],
        ..Default::default()
    };
    let top = std::env::temp_dir().join(format!("jin-stored-file-{}", std::process::id()));
    fs::create_dir(&top).unwrap();
    let folder = "pkg/Tests/";
    let a = "pkg/Tests/A.swift";
    let b = "pkg/Tests/B.swift";
    let outside = "pkg/TestsOther/A.swift";
    fs::create_dir_all(top.join(folder)).unwrap();
    fs::create_dir(top.join("pkg/TestsOther")).unwrap();
    for file in [a, b, outside] {
        fs::write(top.join(file), "").unwrap();
    }
    let manifest = top.join("pkg/Package.swift");
    let mut failures = Vec::new();
    for (row, path, file, expected) in [
        ("placed", a, None, Some(a)),
        ("kept", folder, Some(a), Some(a)),
        ("outside", folder, Some(outside), None),
        ("no file", folder, None, None),
        ("unsaved", folder, None, None),
        ("changed", folder, Some(a), None),
        ("gone", folder, Some(a), None),
    ] {
        let state = top.join(row);
        let case = TestCase::parse(&format!("s:{path}::Suite.test()"), &config.runners[0]).unwrap();
        fs::write(&manifest, "original").unwrap();
        if row != "unsaved" && path == folder {
            let kept = Kept { holders: vec![a.into(), b.into()], file: file.map(String::from) };
            let entries = [(case.id.clone(), kept)].into();
            holders::save(&state, "pkg", &cjin_rows::program_hash(b"original"), &[], &entries);
        }
        if row == "changed" {
            fs::write(&manifest, "changed").unwrap();
        }
        if row == "gone" {
            fs::remove_file(top.join(a)).unwrap();
        }
        let actual = stored_file(&config, &top, &state, &case);
        if actual.as_deref() != expected {
            failures.push(format!("{row}: expected {expected:?}, got {actual:?}"));
        }
    }
    fs::remove_dir_all(top).unwrap();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
