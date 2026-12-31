use std::fs;
use std::path::Path;
use std::process::Command;

pub fn sparse_repo(top: &Path, roots: &[&str]) {
    let write = |path: &str, text: &str| {
        let path = top.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    let listed: Vec<String> = roots.iter().map(|root| format!("'{root}'")).collect();
    write("jin.toml", &format!("levels = ['zut', 'zit', 'rit']\n\n[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = [{}]\n\n\
        [[zone]]\nname = 'a'\npaths = ['crates/a']\n", listed.join(", ")));
    let added: Vec<_> = roots.iter().copied()
        .filter(|root| *root != "." && !Path::new("crates/a").starts_with(root))
        .collect();
    if added.is_empty() {
        write(".gitignore", ".ccting/\ntarget/\n");
        write("Cargo.toml", "[workspace]\nmembers = ['crates/a']\nresolver = '2'\n");
        write("Cargo.lock", "version = 4\n\n[[package]]\nname = \"a\"\nversion = \"0.1.0\"\n");
    } else {
        write(".gitignore", ".ccting/\ntarget/\nCargo.lock\n");
        write("Cargo.toml", "[workspace]\nmembers = ['crates/*']\nresolver = '2'\n");
    }
    write("zone/left/data.txt", "data");
    write("crates/a/Cargo.toml", "[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n");
    write("crates/a/src/lib.rs", "pub fn one() -> u8 { 1 }\n");
    write("crates/a/build.rs", "fn main() {\n    assert!(std::path::Path::new(\"../../jin.toml\").is_file());\n    \
        let _ = std::fs::read_dir(\"../../zone/left\");\n}\n");
    write("crates/a/tests/value.rs", "// codechi:test zut\n#[test]\nfn one() { assert!(a::one() > 0); }\n");
    for root in added {
        let name = root.rsplit('/').next().unwrap();
        write(&format!("{root}/Cargo.toml"), &format!("[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2021'\n"));
        write(&format!("{root}/src/lib.rs"), "pub fn two() -> u8 { 2 }\n");
        write(&format!("{root}/tests/value.rs"), &format!("// codechi:test zut\n#[test]\nfn two() {{ assert_eq!({name}::two(), 2); }}\n"));
    }
    let git = |args: &[&str]| {
        let out = Command::new("git").current_dir(top).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        out.stdout
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "-A"]);
    git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]);
    git(&["sparse-checkout", "set", "--cone", "crates/a"]);
    let files = String::from_utf8(git(&["ls-files", "-t"])).unwrap();
    assert!(files.lines().any(|line| line == "S zone/left/data.txt"), "{files}");
    write("crates/a/tests/value.rs", "// codechi:test zut\n#[test]\nfn one() { assert_eq!(a::one(), 1); }\n");
    git(&["add", "-A"]);
}
