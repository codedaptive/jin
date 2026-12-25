use crate::real_ccting::{git, outside_any_index, private_ccting, quoted, ScratchDaemon};
use cjin_ting::{NotReady, TestFile, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use std::{fs, thread};

const WAIT: Duration = Duration::from_secs(60);

fn missing(answer: &Result<(), NotReady>) -> bool {
    match answer {
        Err(NotReady::NoIndex) => true,
        Err(NotReady::Failed(text)) => text.contains("nothing indexed under"),
        _ => false,
    }
}

fn caught_up(calls: &str) -> bool {
    calls.lines().any(|line| matches!(line.split_whitespace().next(), Some("sync" | "index" | "checkpoint")))
}

fn shown(answer: &Result<(), NotReady>) -> String {
    match answer {
        Ok(()) => "Ok(())".into(),
        Err(error) => format!("{error:?} / {error}"),
    }
}

fn shown_files(files: &Result<Vec<TestFile>, TingError>) -> String {
    match files {
        Ok(files) => format!("{files:?}"),
        Err(error) => format!("{error:?} / {error}"),
    }
}

fn paths(files: &[TestFile]) -> Vec<String> {
    let mut paths: Vec<String> = files.iter().map(|file| file.path.clone()).collect();
    paths.sort();
    paths
}

fn raw(command: &mut Command) -> (Option<i32>, String, String) {
    let output = command.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let text = format!(
        "exit {:?}; stdout {stdout}; stderr {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr).trim(),
    );
    (output.status.code(), stdout, text)
}

fn project_path(stdout: &str) -> Option<String> {
    let answer: serde_json::Value = serde_json::from_str(stdout).ok()?;
    Some(answer.get("projectPath")?.as_str()?.to_owned())
}

fn enclosing(stdout: &str, scratch: &[&Path]) -> Option<String> {
    let project = project_path(stdout)?;
    (!scratch.iter().any(|root| Path::new(&project).starts_with(root))).then_some(project)
}

fn fixture(repo: &Path) {
    git(repo, &["init", "-b", "main"]);
    git(repo, &["config", "user.name", "Fixture"]);
    git(repo, &["config", "user.email", "fixture@example.invalid"]);
    fs::write(repo.join(".git/info/exclude"), ".ccting/\n").unwrap();
    fs::create_dir_all(repo.join("crates/k/src")).unwrap();
    fs::create_dir_all(repo.join("crates/k/tests")).unwrap();
    for (path, text) in [
        ("crates/k/Cargo.toml", "[package]\nname = \"k\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("crates/k/src/lib.rs", "pub fn k() {}\n"),
        ("crates/k/tests/k.rs", "// codechi:test zit\n#[test]\nfn k_runs() { k::k(); }\n"),
    ] {
        fs::write(repo.join(path), text).unwrap();
    }
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-m", "fixture"]);
}

fn logging_wrapper(temp: &Path, wrapper: &Path, log: &Path) -> PathBuf {
    let logged = temp.join("logged-ccting");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> {}\nexec {} \"$@\"\n",
        quoted(log.as_os_str()),
        quoted(wrapper.as_os_str()),
    );
    fs::write(&logged, script).unwrap();
    fs::set_permissions(&logged, fs::Permissions::from_mode(0o700)).unwrap();
    logged
}

fn control_paths(logged: &Path, repo: &Path, log: &Path) -> Vec<String> {
    let control = CliTing::new(logged, repo);
    let ready = control.await_ready(Instant::now() + WAIT, &std::collections::BTreeSet::new());
    let listed = control.test_files(&std::collections::BTreeSet::new());
    match (&ready, &listed) {
        (Ok(()), Ok(files)) if !files.is_empty() => paths(files),
        _ => panic!(
            "setup fault: the indexed repository did not answer\nready: {}\nfiles: {}\ncalls:\n{}",
            shown(&ready),
            shown_files(&listed),
            fs::read_to_string(log).unwrap_or_default(),
        ),
    }
}

fn watch(wrapper: &Path, second: &Path, scratch: &[&Path], start: Instant) -> (String, Option<String>, Option<String>) {
    let mut lines = String::new();
    let mut previous = String::new();
    let mut outside = None;
    let mut project = None;
    while start.elapsed() < WAIT {
        let (code, stdout, text) = raw(Command::new(wrapper).args(["status", "--json"]).arg(second));
        outside = enclosing(&stdout, scratch);
        project = project_path(&stdout).or(project);
        let there = second.join(".ccting").exists();
        let state = format!(".ccting {there}; {text}");
        if state != previous {
            lines.push_str(&format!("+{} ms {state}\n", start.elapsed().as_millis()));
            previous = state;
        }
        if outside.is_some() || (there && code == Some(0)) {
            break;
        }
        thread::sleep(Duration::from_secs(1));
    }
    (lines, outside, project)
}

#[test]
fn a_worktree_without_an_index_gets_tings_own_answer_and_jin_widens_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let canonical = outside_any_index(temp.path());
    let scratch = [canonical.as_path(), temp.path()];
    let repo = temp.path().join("repo");
    let home = temp.path().join("home");
    let state = temp.path().join("ting");
    for folder in [&repo, &home, &state] {
        fs::create_dir(folder).unwrap();
    }
    fixture(&repo);

    let (wrapper, init) = private_ccting(temp.path(), &home, &state, &repo);
    let _daemon = ScratchDaemon(wrapper.clone());
    let (status, stderr) = init.run().unwrap_or_else(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            panic!("ccting is not installed (PATH or CJIN_CCTING)");
        }
        panic!("ccting could not index a scratch repository: {error}");
    });
    assert!(status.success(), "ccting could not index a scratch repository: {stderr}");

    let log = temp.path().join("ccting-calls.log");
    let logged = logging_wrapper(temp.path(), &wrapper, &log);
    let second = temp.path().join("second");
    git(&repo, &["worktree", "add", second.to_str().unwrap(), "-b", "second"]);
    let (_, stdout, text) = raw(Command::new(&wrapper).args(["status", "--json"]).arg(&second));
    if let Some(project) = enclosing(&stdout, &scratch) {
        panic!(
            "setup fault: ccting status for {} answered from {project}, outside the scratch folder {}; Jin was asked nothing\nOUTCOME: Ting answered from an enclosing index ({project})\n{text}",
            second.display(),
            temp.path().display(),
        );
    }

    let control = control_paths(&logged, &repo, &log);
    fs::write(&log, "").unwrap();
    let start = Instant::now();

    let first = CliTing::new(&logged, &second).await_ready(start + WAIT, &std::collections::BTreeSet::new());
    let first_ms = start.elapsed().as_millis();
    let first_calls = fs::read_to_string(&log).unwrap_or_default();

    let (watched, enclosed, project) = watch(&wrapper, &second, &scratch, start);
    if let Some(outside) = enclosed {
        panic!(
            "setup fault: ccting status for {} answered from {outside}, outside the scratch folder {}; Jin is asked nothing more\nOUTCOME: Ting answered from an enclosing index ({outside})\nfirst: {} at +{first_ms} ms\nfirst calls:\n{first_calls}watch:\n{watched}",
            second.display(),
            temp.path().display(),
            shown(&first),
        );
    }

    let jin2 = CliTing::new(&logged, &second);
    let last = jin2.await_ready(Instant::now() + WAIT, &std::collections::BTreeSet::new());
    let last_ms = start.elapsed().as_millis();
    let files = jin2.test_files(&std::collections::BTreeSet::new());
    let files_ms = start.elapsed().as_millis();
    let calls = fs::read_to_string(&log).unwrap_or_default();
    let (_, final_stdout, final_status) = raw(Command::new(&wrapper).args(["status", "--json"]).arg(&second));

    let (_, _, version) = raw(Command::new(&wrapper).arg("--version"));
    let initialized = serde_json::from_str::<serde_json::Value>(&final_stdout).ok().and_then(|answer| answer["initialized"].as_bool());
    let outcome = match initialized {
        Some(true) => "OUTCOME: Ting built or copied an index for the unindexed worktree",
        Some(false) => "OUTCOME: Ting answered missing and stayed idle",
        None => "OUTCOME: Ting's status reading named neither an index nor a missing one",
    };
    let record = format!(
        "M18-T2 RECORD\nccting --version: {version}\n{outcome}\nfinal status: {final_status}\nstatus projectPath: {project:?}\nfirst: {} at +{first_ms} ms\nfirst calls:\n{first_calls}watch:\n{watched}last: {} at +{last_ms} ms\nfiles: {} at +{files_ms} ms\ncontrol files: {control:?}\ncalls since start:\n{calls}",
        shown(&first),
        shown(&last),
        shown_files(&files),
    );
    writeln!(std::io::stderr(), "{record}").unwrap();

    if missing(&first) {
        assert!(!caught_up(&first_calls), "Jin started a catch-up for a missing index\n{record}");
    }
    if last.is_ok() {
        let found = files.as_deref().map(paths);
        assert_eq!(found.as_ref().ok(), Some(&control), "Jin is ready but the worktree's test files differ from the control's\n{record}");
    } else {
        assert!(missing(&first), "Jin is not ready but its first answer was not a missing index\n{record}");
        assert!(
            matches!(files, Err(TingError::NoIndex(_) | TingError::NothingIndexedUnder(_) | TingError::NotReady(_))),
            "Jin is not ready but its listing was not a not-ready answer\n{record}"
        );
        assert!(!caught_up(&calls), "Jin is not ready but started a catch-up\n{record}");
    }
}
