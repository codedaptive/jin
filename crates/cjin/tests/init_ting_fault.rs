// codechi:test zit
#[path = "support/write.rs"]
mod write;
use write::write;
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn init_reports_unavailable_ting_as_a_tool_fault_without_changing_config() {
    let mut failed = Vec::new();
    for case in ["not installed", "no index"] {
        let result = std::panic::catch_unwind(|| {
            #[cfg(unix)]
            let dir = scratch_procs::StateTemp::new(tempfile::tempdir().unwrap());
            #[cfg(not(unix))]
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\"]\nresolver = \"2\"\n");
            write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
            write(top, "crates/a/src/lib.rs", "pub fn one() -> u32 { 1 }\n");
            write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates/a\"]\n\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n");
            for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
                assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success(), "{case}: git {args:?}");
            }
            let mut ting = top.join("no-such-ccting");
            if case == "no index" {
                ting = scratch_ting::write_program(
                    &ting,
                    "#!/bin/sh\necho \"Ting not initialized in $*\" >&2\nexit 1\n",
                    "@echo off\r\necho Ting not initialized in %* 1>&2\r\nexit /b 1\r\n",
                );
            }
            for folder in ["home", "ting", "jin"] {
                std::fs::create_dir_all(top.join(folder)).unwrap();
            }
            let before = std::fs::read(top.join("jin.toml")).unwrap();
            let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
            let home = std::env::var_os("HOME").map(PathBuf::from);
            for (var, built, under_home) in [
                ("RUSTUP_HOME", option_env!("RUSTUP_HOME"), Some(".rustup")),
                ("CARGO_HOME", option_env!("CARGO_HOME"), Some(".cargo")),
                ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"), None),
                ("CARGO", option_env!("CARGO"), Some(".cargo/bin/cargo")),
            ] {
                if std::env::var_os(var).is_none() {
                    if let Some(value) = built.map(PathBuf::from).or_else(|| Some(home.as_ref()?.join(under_home?))) {
                        command.env(var, value);
                    }
                }
            }
            let out = command.current_dir(top).env_remove("CJIN_CONFIG")
                .env("HOME", top.join("home"))
                .env("CCTING_STATE_DIR", top.join("ting"))
                .env("CCTING_DAEMON_RETRY_MS", "0")
                .env("CJIN_STATE_DIR", top.join("jin"))
                .env("CARGO_TARGET_DIR", top.join("target"))
                .env("CJIN_CCTING", &ting).arg("init").output().unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            let tail = stderr.lines().rfind(|line| !line.trim().is_empty()).unwrap_or("");
            assert_eq!(out.status.code(), Some(4), "{case}: stderr tail: {tail}");
            assert!(tail.starts_with("cjin: tool fault: no-ting; slower path: "), "{case}: stderr tail: {tail}");
            assert_eq!(std::fs::read(top.join("jin.toml")).unwrap(), before, "{case}: jin.toml changed");
        });
        if result.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
