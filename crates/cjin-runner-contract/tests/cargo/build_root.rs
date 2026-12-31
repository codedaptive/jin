// codechi:test rit
use super::{env, fixture, fs, Cargo, Execution, Path, Runner, TestCase};
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const RUSTC: &str = r#"#!/bin/sh
bin=${0%/*}
if [ "$1" = -vV ]; then
    "$bin/real/rustc" -vV | sed -e "s/^rustc .*/rustc 1.0.0/" -e "s/^release: .*/release: 1.0.0/"
    exit
fi
exec "$bin/real/rustc" "$@"
"#;

const CARGO: &str = r#"#!/bin/sh
bin=${0%/*}
if [ "$1" = -V ]; then
    echo 'cargo 9.9.9'
    exit 0
fi
exec "$bin/real/cargo" "$@"
"#;

#[test]
fn a_member_is_saved_with_the_versions_of_the_root_that_builds_it() {
    if env::var_os("JIN_CARGO_BUILD_ROOT").is_none() {
        let home = tempfile::tempdir().unwrap();
        let bin = home.path().canonicalize().unwrap();
        for (tool, script) in [("cargo", CARGO), ("rustc", RUSTC)] {
            fs::write(bin.join(tool), script).unwrap();
            fs::set_permissions(bin.join(tool), fs::Permissions::from_mode(0o700)).unwrap();
        }
        std::os::unix::fs::symlink(Path::new(env!("CARGO")).parent().unwrap(), bin.join("real")).unwrap();
        let path = env::var_os("PATH").unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", "cargo::build_root::a_member_is_saved_with_the_versions_of_the_root_that_builds_it"])
            .env("PATH", env::join_paths(std::iter::once(bin.clone()).chain(env::split_paths(&path))).unwrap())
            .env("JIN_CARGO_BUILD_ROOT", "1").env("CARGO", bin.join("cargo"))
            .env_remove("CARGO_TARGET_DIR").env("CARGO_HOME", bin.join("home"))
            .env("CARGO_NET_OFFLINE", "true").output().unwrap();
        assert!(output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
        return;
    }
    let tracked = ["tools/Cargo.toml", "tools/src/main.rs", "tools/member/Cargo.toml", "tools/member/src/main.rs"];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        fs::create_dir(top.join(".cargo")).unwrap();
        let rustc = Path::new(env!("CARGO")).with_file_name("rustc");
        fs::write(top.join(".cargo/config.toml"), format!("[build]\nrustc='{}'\n", rustc.display())).unwrap();
        for (folder, manifest) in [
            ("tools", "[package]\nname='tools'\nversion='0.1.0'\n[workspace]\nmembers=['member']\n"),
            ("tools/member", "[package]\nname='member'\nversion='0.1.0'\n"),
        ] {
            fs::create_dir_all(top.join(folder).join("src")).unwrap();
            fs::write(top.join(folder).join("Cargo.toml"), manifest).unwrap();
            fs::write(top.join(folder).join("src/main.rs"), "fn main() {}\n").unwrap();
        }
        let mut config = super::config("cargo");
        config.runners[0].roots = vec!["tools".into()];
        let runner = &config.runners[0];
        let cargo = Cargo::new(Execution { config: &config, ..ctx });
        let member = TestCase::parse("r:tools/member/bin/member::t", runner).unwrap();
        crate::versions::check_versions(&cargo, runner, Path::new("tools"), || {
            cargo.prebuild_cargo(&["tools/member".into()]);
        }, Some(&[("rustc", "1.0.0"), ("cargo", "9.9.9")]));
        assert_eq!(cargo.root_of(runner, &member).as_deref(), Some("tools"));
        assert_eq!(cargo.tool_versions(runner, Path::new("tools/member")), None);
    });
}
