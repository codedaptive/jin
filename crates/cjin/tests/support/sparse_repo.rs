use crate::write::write;
use std::path::Path;
use std::process::Command;

pub fn sparse_repo(top: &Path, roots: &[&str], files: &[(&str, &str)], cone: &str) {
    write(top, ".gitignore", ".ccting/\ntarget/\nCargo.lock\n");
    write(top, "Cargo.toml", "[workspace]\nmembers = ['crates/*']\nresolver = '2'\n");
    for root in roots {
        let name = root.rsplit('/').next().unwrap();
        write(top, &format!("{root}/Cargo.toml"), &format!("[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2021'\n"));
        write(top, &format!("{root}/src/lib.rs"), "pub fn one() -> u8 { 1 }\n");
        write(top, &format!("{root}/tests/value.rs"), &format!("// codechi:test zut\n#[test]\nfn one() {{ assert_eq!({name}::one(), 1); }}\n"));
    }
    for (path, text) in files {
        write(top, path, text);
    }
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"],
        &["sparse-checkout", "set", "--cone", cone],
    ] {
        let out = Command::new("git").current_dir(top).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    }
}
