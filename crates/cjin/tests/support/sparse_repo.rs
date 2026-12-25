use std::fs;
use std::path::Path;
use std::process::Command;

pub fn sparse_repo(top: &Path, roots: &[&str]) {
    let write = |path: &str, text: &str| {
        let path = top.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write(".gitignore", ".ccting/\ntarget/\nCargo.lock\n");
    write("Cargo.toml", "[workspace]\nmembers = ['crates/*']\nresolver = '2'\n");
    for root in roots {
        let name = root.rsplit('/').next().unwrap();
        write(&format!("{root}/Cargo.toml"), &format!("[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2021'\n"));
        write(&format!("{root}/src/lib.rs"), "pub fn one() -> u8 { 1 }\n");
        write(&format!("{root}/tests/value.rs"), &format!("// codechi:test zut\n#[test]\nfn one() {{ assert_eq!({name}::one(), 1); }}\n"));
    }
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"],
        &["sparse-checkout", "set", "--cone", "crates/a"],
    ] {
        let out = Command::new("git").current_dir(top).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    }
}
