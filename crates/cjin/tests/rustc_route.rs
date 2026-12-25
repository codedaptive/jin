// codechi:test zit
#![cfg(unix)]

use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "json/throwaway_repo.rs"]
mod throwaway_repo;

#[test]
fn the_route_runs_the_named_program_and_exits_with_its_code() {
    let repo = throwaway_repo::throwaway_repo(&[("jin.toml", "levels=['zut','zit','rit']\n")]);
    let temp = scratch_procs::StateTemp::new(tempfile::tempdir().unwrap());
    let script = temp.path().join("stand-in");
    let mut actual = Vec::new();
    for contents in [
        "#!/bin/sh\necho \"out:$1:${CJIN_RUSTC_ROUTE-unset}\"\necho \"err:$2\" >&2\nexit 7\n",
        "#!/bin/sh\necho \"out:$1:${CJIN_RUSTC_ROUTE-unset}\"\necho \"err:$2\" >&2\nexit 0\n",
    ] {
        std::fs::write(&script, contents).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_cjin"))
            .current_dir(repo.path())
            .env_remove("CJIN_CONFIG")
            .env_remove("CJIN_CALLER_RUSTC_WRAPPER")
            .env("CJIN_RUSTC_ROUTE", repo.path())
            .env("CJIN_STATE_DIR", temp.path().join("state"))
            .env("CCTING_STATE_DIR", temp.path().join("ting"))
            .env("CCTING_DAEMON_RETRY_MS", "0")
            .env("HOME", temp.path())
            .arg(&script)
            .args(["a", "b"])
            .output()
            .unwrap();
        actual.push((
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        ));
    }
    assert_eq!(actual, [
        (Some(7), "out:a:unset\n".into(), "err:b\n".into()),
        (Some(0), "out:a:unset\n".into(), "err:b\n".into()),
    ]);
}

fn routed(route: &Path, temp: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
    command.current_dir(route)
        .env_remove("CJIN_CONFIG")
        .env_remove("CJIN_CALLER_RUSTC_WRAPPER")
        .env("CJIN_RUSTC_ROUTE", route)
        .env("CJIN_STATE_DIR", temp.join("state"))
        .env("CCTING_STATE_DIR", temp.join("ting"))
        .env("CCTING_DAEMON_RETRY_MS", "0")
        .env("HOME", temp);
    command
}

fn stand_in(path: PathBuf, contents: &str) -> PathBuf {
    std::fs::write(&path, contents).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[test]
fn a_routed_program_killed_by_a_signal_exits_1() {
    let repo = throwaway_repo::throwaway_repo(&[("jin.toml", "levels=['zut','zit','rit']\n")]);
    let temp = scratch_procs::StateTemp::new(tempfile::tempdir().unwrap());
    let output = routed(repo.path(), temp.path())
        .arg(stand_in(temp.path().join("stand-in"), "#!/bin/sh\necho started\nkill -9 $$\n"))
        .output()
        .unwrap();
    assert_eq!((output.status.code(), output.stdout), (Some(1), b"started\n".to_vec()));
}

#[test]
fn a_source_under_the_route_reached_through_a_symlink_goes_to_rustc_and_one_outside_to_the_callers_wrapper() {
    let repo = throwaway_repo::throwaway_repo(&[("src/lib.rs", "")]);
    let temp = scratch_procs::StateTemp::new(tempfile::tempdir().unwrap());
    let link = temp.path().join("link");
    symlink(repo.path(), &link).unwrap();
    let outside = temp.path().join("outside.rs");
    std::fs::write(&outside, "").unwrap();
    let rustc = stand_in(temp.path().join("rustc"), "#!/bin/sh\necho \"rustc:$*\"\n");
    let wrapper = stand_in(temp.path().join("wrapper"), "#!/bin/sh\necho \"wrapper:$*\"\n");
    let actual = [Path::new("src/lib.rs"), outside.as_path()].map(|source| {
        let output = routed(&link, temp.path())
            .env("CJIN_CALLER_RUSTC_WRAPPER", &wrapper)
            .arg(&rustc)
            .args(["--crate-name", "a"])
            .arg(source)
            .output()
            .unwrap();
        (output.status.code(), String::from_utf8(output.stdout).unwrap())
    });
    assert_eq!(actual, [
        (Some(0), "rustc:--crate-name a src/lib.rs\n".into()),
        (Some(0), format!("wrapper:{} --crate-name a {}\n", rustc.display(), outside.display())),
    ]);
}
