// codechi:test zit
#![cfg(windows)]

use std::process::Command;

#[path = "json/throwaway_repo.rs"]
mod throwaway_repo;

fn normalized(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap().replace("\r\n", "\n")
        .split('\n')
        .map(|line| line.trim_end_matches(' '))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_route_runs_a_cmd_stand_in_and_exits_with_its_code() {
    let repo = throwaway_repo::throwaway_repo(&[("jin.toml", "levels=['zut','zit','rit']\n")]);
    let temp = tempfile::tempdir().unwrap();
    let script = temp.path().join("stand-in.cmd");
    let actual = [7, 0].map(|code| {
        std::fs::write(&script, format!(
            "@echo off\r\necho out:%1:%CJIN_RUSTC_ROUTE%\r\n>&2 echo err:%2\r\nexit /b {code}\r\n"
        )).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_cjin"))
            .current_dir(repo.path())
            .env_remove("CJIN_CONFIG")
            .env_remove("CJIN_CALLER_RUSTC_WRAPPER")
            .env("CJIN_RUSTC_ROUTE", repo.path())
            .env("CJIN_STATE_DIR", temp.path().join("state"))
            .env("CCTING_STATE_DIR", temp.path().join("ting"))
            .env("HOME", temp.path())
            .env("USERPROFILE", temp.path())
            .arg(&script)
            .args(["a", "b"])
            .output()
            .unwrap();
        (output.status.code(), normalized(output.stdout), normalized(output.stderr))
    });
    assert_eq!(actual, [
        (Some(7), "out:a:\n".into(), "err:b\n".into()),
        (Some(0), "out:a:\n".into(), "err:b\n".into()),
    ]);
}
