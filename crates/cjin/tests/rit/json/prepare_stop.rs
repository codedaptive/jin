// codechi:test rit
use super::{ready_ting, scratch_ting, throwaway_repo, Fixture};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Stdio;

#[test]
fn a_told_stop_while_runners_prepare_exits_5_with_the_told_line_and_no_fault() {
    let fixture = Fixture::new();
    fixture.config("levels=['zut']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=['sample']\n");
    let repo = throwaway_repo(&[
        ("sample/Cargo.toml", "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n"),
        ("sample/Cargo.lock", "version = 3\n\n[[package]]\nname = \"sample\"\nversion = \"0.1.0\"\n"),
        ("sample/src/lib.rs", "#[cfg(test)] mod tests { #[test] fn reads() { std::fs::read(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/input\")).unwrap(); } }\n"),
        ("sample/input", "one"),
        (".gitignore", "target/\n.ccting/\n"),
    ]);
    let ting = scratch_ting::ScratchTing::stand_in();
    ready_ting::ready_ting(&ting);
    let cargo = fixture.0.join("cargo");
    fs::write(&cargo, format!(r#"#!/bin/sh
if [ "$1" = build ] && [ -f "$0.stop" ]; then
    until [ -s "$0.stop" ]; do sleep 0.1; done
    read -r pid < "$0.stop"
    kill -TERM "$pid"
    exec sleep 60
fi
exec '{}' "$@"
"#, env!("CARGO").replace('\'', "'\\''"))).unwrap();
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o700)).unwrap();
    let mut prove = fixture.command();
    prove.current_dir(repo.path()).env("CARGO", &cargo).env("CJIN_CCTING", ting.wrapper())
        .args(["prove", "--level", "zut", "--full", "--because", "prepare", "--json"]);
    let warm = prove.output().unwrap();
    assert_eq!(warm.status.code(), Some(0), "{warm:?}");
    let listed: serde_json::Value = serde_json::from_slice(&warm.stdout).unwrap();
    assert_eq!(listed["ran"], 1, "{listed}");

    fs::write(repo.path().join("sample/input"), "two").unwrap();
    let stop = cargo.with_extension("stop");
    fs::write(&stop, "").unwrap();
    let child = prove.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    fs::write(&stop, format!("{}\n", child.id())).unwrap();
    let out = child.wait_with_output().unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(out.status.code(), Some(5), "{report}");
    assert_eq!(report["exit"], 5, "{report}");
    assert!(report["fault"].is_null(), "{report}");
    assert!(!report.to_string().contains("tool fault:"), "{report}");
    let findings: Vec<&str> = report["findings"].as_array().unwrap().iter().filter_map(serde_json::Value::as_str).collect();
    assert!(findings.contains(&"the Cargo build was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."), "{report}");
    let told: Vec<&str> = findings.into_iter().chain(report["work_stopped"].as_str())
        .flat_map(str::lines).filter(|line| line.starts_with("Jin was told to stop; ")).collect();
    assert_eq!(told.len(), 1, "{report}");
    assert!(report["work_stopped"].as_str().unwrap().starts_with("Jin was told to stop; "), "{report}");
    assert!(told[0].contains(" 1 run "), "{report}");
    assert_eq!(report["ran"], 0, "{report}");
    assert_eq!(report["tests"][0]["test"], "rs:sample/unit/sample::tests::reads", "{report}");
    assert_eq!(report["tests"][0]["outcome"], "unproven", "{report}");
}
