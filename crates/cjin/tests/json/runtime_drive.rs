//! Prepare the signed program outside the recorded tests. Each fixture runs
//! through cjin, including the case that deliberately launches an unseen child.
#[cfg(target_os = "macos")]
mod fixture;
#[cfg(target_os = "macos")]
use cjin_store::RegistrationIndex;
#[cfg(target_os = "macos")]
use fixture::{registered, Fixture};
#[cfg(target_os = "macos")]
use std::{fs, path::PathBuf, process::Command};

fn main() {
    #[cfg(target_os = "macos")]
    {
        runtime_by_name_and_path_tracks_only_the_installed_bytes();
        cannot_prepare_copy_names_original_and_refuses();
    }
}

#[cfg(target_os = "macos")]
const NAME: &str = "jin-runtime-fixture";

#[cfg(target_os = "macos")]
fn tools(fixture: &Fixture) -> PathBuf {
    let repo = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap();
    fixture.0.join(repo.id).join("tools")
}

/// Keep the installed fixture separate from Jin's private state and the copies it owns.
#[cfg(target_os = "macos")]
fn build(dir: &Fixture, version: &str) -> PathBuf {
    let source = dir.0.join("fixture.c");
    let program = dir.0.join(NAME);
    fs::write(&source, format!("#include <stdio.h>\nint main(void) {{ puts(\"{version}\"); }}")).unwrap();
    let built = Command::new("/usr/bin/clang").arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(built.status.success(), "{built:?}");
    let signed = Command::new("/usr/bin/codesign")
        .args(["--force", "--sign", "-", "--options", "runtime"])
        .arg(&program)
        .output()
        .unwrap();
    assert!(signed.status.success(), "{signed:?}");
    program
}

#[cfg(target_os = "macos")]
fn runtime_by_name_and_path_tracks_only_the_installed_bytes() {
    let dir = Fixture::new();
    let fixture = Fixture::new();
    let program = build(&dir, "one");
    let original = fs::read(&program).unwrap();
    fixture.pytest(
        2,
        &format!(
            r#"import subprocess
    os.environ["PATH"] = os.environ["JIN_TOOLS"] + ":{dir}:" + os.environ["PATH"]
    name = "{NAME}" if sys.argv[-1].endswith("_1") else "{program}"
    child = subprocess.Popen([name], stdout=subprocess.PIPE)
    output = child.communicate()[0]
    assert child.returncode == 0
    open(os.path.join("{dir}", sys.argv[-1].split("::")[-1]), "wb").write(output)
    link = os.path.join(os.environ["JIN_TOOLS"], "{NAME}")
    copy = os.readlink(link)
    folder = os.environ["JIN_TRACE_DIR"].split(":")[-1]
    report = b"".join(open(os.path.join(folder, str(pid)), "rb").read() for pid in (os.getpid(), child.pid))
    event = b"Y%d\0%s\0\0{program}\0" % (child.pid, os.fsencode(copy))
    assert event in report"#,
            dir = dir.0.display(),
            program = program.display()
        ),
    );
    assert_eq!(fixture.run(&["prove", "--record"], 0)["ran"], 2);
    assert_eq!(fs::read(&program).unwrap(), original);
    let outputs = |expected| {
        for n in 1..=2 {
            let path = dir.0.join(format!("test_{n}"));
            assert_eq!(fs::read_to_string(path).unwrap(), expected);
        }
    };
    outputs("one\n");
    registered(&fixture, &program, 2);
    let link = tools(&fixture).join(NAME);
    let first = fs::read_link(&link).unwrap();
    assert_eq!(fixture.run(&["prove"], 0)["answered"], 2);
    let modified = program.metadata().unwrap().modified().unwrap();
    build(&dir, "two");
    fs::File::options().write(true).open(&program).unwrap().set_modified(modified).unwrap();
    let replacement = fs::read(&program).unwrap();
    assert_ne!(original, replacement);
    assert_eq!(original.len(), replacement.len());
    assert_eq!(fixture.run(&["prove"], 0)["ran"], 2);
    outputs("two\n");
    let second = fs::read_link(link).unwrap();
    assert_ne!(first.parent(), second.parent());
    assert!(first.is_file() && second.is_file());
    assert_eq!(fs::read(&program).unwrap(), replacement);
    registered(&fixture, &program, 2);
    // A cached image that still has the runtime flag must never produce a proof.
    let bad = Fixture::new();
    let cache = tools(&bad).join(".hardened").join(second.parent().unwrap().file_name().unwrap());
    fs::create_dir_all(&cache).unwrap();
    fs::copy(&program, cache.join(NAME)).unwrap();
    refusal(&bad, &program, "no traceable signature");
    println!("name, full path, replacement and untraceable cache passed");
}

#[cfg(target_os = "macos")]
fn cannot_prepare_copy_names_original_and_refuses() {
    let dir = Fixture::new();
    let fixture = Fixture::new();
    let program = build(&dir, "one");
    let before = fs::read(&program).unwrap();
    let tools = tools(&fixture);
    fs::create_dir_all(&tools).unwrap();
    fs::write(tools.join(".hardened"), "not a directory").unwrap();
    refusal(&fixture, &program, "cannot prepare traced copy");
    assert_eq!(fs::read(program).unwrap(), before);
    println!("cannot-copy refusal passed");
}

#[cfg(target_os = "macos")]
fn refusal(fixture: &Fixture, program: &std::path::Path, reason: &str) {
    fixture.pytest(1, &format!("import subprocess; subprocess.run([{program:?}], check=True)"));
    let value = fixture.run(&["prove", "--record"], 3);
    let message = value["refusal"].as_str().unwrap();
    assert!(message.contains(program.to_str().unwrap()) && message.contains(reason), "{message}");
    assert!(fixture.store().registrations_index().unwrap().is_empty());
}
