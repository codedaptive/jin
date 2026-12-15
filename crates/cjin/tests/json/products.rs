//! A real workspace with two ways to run the same product and an undeclared build input.
use super::{Command, Fixture, Value, fs};
use std::{env, path::Path};

const MAIN: &str = r#"fn main() { assert!(cfg!(debug_assertions)); print!("v1-{}", env!("VALUE")); }"#;
const SCRIPT: &str = r#"fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-env=VALUE={}", std::fs::read_to_string("../hidden").unwrap());
}"#;
const TEST: &str = r#"
fn check(program: &str) {
    let out = std::process::Command::new(program).output().unwrap();
    assert!(out.status.success() && out.stdout.starts_with(b"v"), "{out:?}");
}
#[test] fn by_env() { check(env!("CARGO_BIN_EXE_visitor")); }
#[test] fn by_path() { check("../target/debug/visitor"); }
"#;

enum App<'a> { Script, Plain(&'a str), Docs }

/// Build only the targets the case exercises. The visitor itself has no unit tests.
fn workspace(top: &Path, app: App<'_>) {
    let repo = cjin_repo_git::open_repo(&env::current_dir().unwrap()).unwrap();
    let objects = cjin_repo_git::git_lines(&repo.top, &["rev-parse", "--path-format=absolute", "--git-path", "objects"]).unwrap();
    fs::create_dir_all(top.join("app/src")).unwrap();
    cjin_repo_git::git_lines(top, &["init", "-q"]).unwrap();
    fs::write(top.join(".git/objects/info/alternates"), format!("{}\n", objects[0])).unwrap();
    fs::write(top.join(".git/HEAD"), format!("{}\n", repo.id)).unwrap();
    fs::write(top.join(".gitignore"), "/target\n").unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['app']\nresolver='2'\n[profile.test]\ndebug=0\nincremental=false\ncodegen-units=1\n").unwrap();
    let mut manifest = "[package]\nname='visitor'\nversion='0.1.0'\nedition='2021'\n".to_string();
    if matches!(app, App::Docs) {
        manifest.push_str("[lib]\ntest=false\n");
    } else {
        manifest.push_str("[[bin]]\nname='visitor'\npath='src/main.rs'\ntest=false\n");
        let main = if let App::Plain(value) = app {
            MAIN.replace("env!(\"VALUE\")", &format!("{value:?}"))
        } else {
            fs::write(top.join("app/build.rs"), SCRIPT).unwrap();
            fs::write(top.join("hidden"), "one").unwrap();
            MAIN.to_owned()
        };
        fs::create_dir_all(top.join("app/tests")).unwrap();
        fs::write(top.join("app/src/main.rs"), main).unwrap();
        fs::write(top.join("app/tests/launch.rs"), TEST).unwrap();
    }
    fs::write(top.join("app/Cargo.toml"), manifest).unwrap();
    fs::write(top.join("Cargo.lock"), "version = 4\n\n[[package]]\nname = \"visitor\"\nversion = \"0.1.0\"\n").unwrap();
    cjin_repo_git::git_lines(top, &["add", "."]).unwrap();
}

enum Change { Source, ScriptInput, Profile }

#[test]
fn a_program_source_edit_reruns_both_launches() { launches(Change::Source); }

#[test]
fn an_undeclared_script_read_reruns_both_launches() { launches(Change::ScriptInput); }

#[test]
fn a_release_image_cannot_stand_in_for_the_traced_product() { launches(Change::Profile); }

fn prepare(fixture: &Fixture, cmd: &mut Command) {
    let top = fixture.0.join("project");
    let bin = Path::new(env!("CARGO")).parent().unwrap();
    let path = env::var_os("PATH").unwrap();
    let path = env::join_paths([bin.to_owned()].into_iter().chain(env::split_paths(&path))).unwrap();
    if let Some(toolchains) = bin.parent().and_then(Path::parent).filter(|p| p.ends_with("toolchains")) {
        cmd.env("RUSTUP_HOME", toolchains.parent().unwrap());
    }
    let sdk = Path::new("/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk");

    if cfg!(target_os = "macos") && sdk.is_dir() {
        cmd.env("SDKROOT", sdk);
    }
    cmd.current_dir(&top).env("CARGO", env!("CARGO")).env("PATH", &path)
        .env("CARGO_HOME", fixture.0.join("home")).env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", top.join("target")).env("RUSTC_WRAPPER", "");
}

fn prove(fixture: &Fixture, record: bool, expected: i32) -> Value {
    let mut cmd = fixture.command();
    prepare(fixture, &mut cmd);
    cmd.env("CJIN_STATE_DIR", fixture.0.join("state")).args(["prove", "--json"]);
    if record { cmd.arg("--record"); }
    let out = cmd.output().unwrap();
    assert_eq!(out.status.code(), Some(expected), "{out:?}");
    serde_json::from_slice::<Value>(&out.stdout).unwrap()
}

fn launches(change: Change) {
    let fixture = Fixture::new();
    let top = fixture.0.join("project");
    workspace(&top, if matches!(change, Change::ScriptInput) { App::Script } else { App::Plain("one") });
    fixture.config("[[runner]]\nname='rs'\nkind='cargo'\nroots=['app']");
    let prove = |record, expected| prove(&fixture, record, expected);
    let first = prove(true, 5);
    assert_eq!(first["remaining"], 2, "{first}");
    for test in first["tests"].as_array().unwrap() {
        assert_eq!(test["outcome"], "unproven");
        assert!(test["result_id"].is_null());
        assert!(test["why"].to_string().contains("program visitor is now built under the tracer; prove again"), "{test}");
    }
    let program = top.join("target/debug/visitor");
    let output = || Command::new(&program).output().unwrap().stdout;
    if matches!(change, Change::Profile) {
        // Replace only the published image, leaving Cargo's fingerprints and linked files intact.
        let stale = top.join("target/release/visitor");
        let mut cargo = Command::new(env!("CARGO"));
        prepare(&fixture, &mut cargo);
        let build = cargo.args(["build", "--offline", "--release", "--bin", "visitor"]).output().unwrap();
        assert!(build.status.success(), "{build:?}");
        fs::rename(stale, &program).unwrap();
    }
    assert_eq!(prove(true, 0)["ran"], 2);
    assert_eq!(output(), b"v1-one");
    let expected = match change {
        Change::Profile => {
            assert_eq!(prove(false, 0)["answered"], 2);
            return;
        }
        Change::Source => {
            let source = top.join("app/src/main.rs");
            fs::write(&source, fs::read_to_string(&source).unwrap().replace("v1", "v2")).unwrap();
            b"v2-one"
        }
        Change::ScriptInput => {
            fs::write(top.join("hidden"), "two").unwrap();
            b"v1-two"
        }
    };
    assert_eq!(prove(false, 0)["ran"], 2);
    assert_eq!(output(), expected);
}

mod evidence;
mod locking;
